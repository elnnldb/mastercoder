//! Lab 09-02 — Setup / hold teaching counters
//! Failure modes: timing-violation · zero-budget · sample-early

#[derive(Debug, Clone, Copy)]
pub struct TimingBudget {
    pub setup_ticks: u64,
    pub hold_ticks: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct SampleEvent {
    pub data_stable_from: u64,
    pub clock_edge: u64,
    pub data_stable_until: u64,
}

pub fn validate_budget(b: TimingBudget) -> Result<(), &'static str> {
    if b.setup_ticks == 0 || b.hold_ticks == 0 {
        Err("zero-budget")
    } else {
        Ok(())
    }
}

pub fn check_setup_hold(ev: SampleEvent, budget: TimingBudget) -> Result<(), &'static str> {
    validate_budget(budget)?;
    if ev.clock_edge < ev.data_stable_from {
        return Err("sample-early");
    }
    let setup = ev.clock_edge - ev.data_stable_from;
    if setup < budget.setup_ticks {
        return Err("timing-violation");
    }
    if ev.data_stable_until < ev.clock_edge {
        return Err("timing-violation");
    }
    let hold = ev.data_stable_until - ev.clock_edge;
    if hold < budget.hold_ticks {
        return Err("timing-violation");
    }
    Ok(())
}

pub fn reject_violation_vector() -> Result<(), &'static str> {
    let budget = TimingBudget {
        setup_ticks: 3,
        hold_ticks: 2,
    };
    let bad = SampleEvent {
        data_stable_from: 10,
        clock_edge: 11, // setup=1 < 3
        data_stable_until: 20,
    };
    match check_setup_hold(bad, budget) {
        Err("timing-violation") => Ok(()),
        Ok(_) => Err("missed-violation"),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_window() {
        let b = TimingBudget {
            setup_ticks: 2,
            hold_ticks: 2,
        };
        assert!(check_setup_hold(
            SampleEvent {
                data_stable_from: 0,
                clock_edge: 5,
                data_stable_until: 10,
            },
            b
        )
        .is_ok());
    }

    #[test]
    fn violations() {
        assert_eq!(
            validate_budget(TimingBudget {
                setup_ticks: 0,
                hold_ticks: 1
            }),
            Err("zero-budget")
        );
        assert!(reject_violation_vector().is_ok());
        assert_eq!(
            check_setup_hold(
                SampleEvent {
                    data_stable_from: 5,
                    clock_edge: 4,
                    data_stable_until: 10,
                },
                TimingBudget {
                    setup_ticks: 1,
                    hold_ticks: 1
                }
            ),
            Err("sample-early")
        );
    }
}
