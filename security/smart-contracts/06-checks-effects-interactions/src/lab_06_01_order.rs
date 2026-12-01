//! Lab 06-01 — Checks-Effects-Interactions order
//!
//! **WHY:** CEI orders state updates before external calls so reentrant callers
//! observe settled balances. Traces encode step kinds for static checking.
//! **WORKED EXAMPLE:** `[Check, Effect, Interact]` passes; shuffled order fails.
//! **HARD MODE:** Wipe; rebuild Step + validate_cei with phase machine.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Check,
    Effect,
    Interact,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CeiErr {
    EmptyTrace,
    OutOfOrder { index: usize, step: Step, expected_phase: &'static str },
    EffectAfterInteraction { index: usize },
}

/// Validate a full CEI-shaped trace: any Checks, then Effects, then Interacts.
pub fn validate_cei(steps: &[Step]) -> Result<(), CeiErr> {
    if steps.is_empty() {
        return Err(CeiErr::EmptyTrace);
    }
    // phase: 0=check, 1=effect, 2=interact
    let mut phase = 0u8;
    for (index, step) in steps.iter().enumerate() {
        match step {
            Step::Check => {
                if phase > 0 {
                    return Err(CeiErr::OutOfOrder {
                        index,
                        step: *step,
                        expected_phase: "check-before-effect",
                    });
                }
            }
            Step::Effect => {
                if phase > 1 {
                    return Err(CeiErr::EffectAfterInteraction { index });
                }
                phase = phase.max(1);
            }
            Step::Interact => {
                phase = 2;
            }
        }
    }
    Ok(())
}

pub fn parse_step(s: &str) -> Option<Step> {
    match s {
        "check" => Some(Step::Check),
        "effect" => Some(Step::Effect),
        "interact" => Some(Step::Interact),
        _ => None,
    }
}

/// Compatibility: exact classic three-step sequence.
pub fn cei_ok(steps: &[&str]) -> bool {
    steps == ["check", "effect", "interact"]
}

pub fn validate_strs(steps: &[&str]) -> Result<(), CeiErr> {
    let parsed: Result<Vec<_>, _> = steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            parse_step(s).ok_or(CeiErr::OutOfOrder {
                index: i,
                step: Step::Check,
                expected_phase: "known-step",
            })
        })
        .collect();
    validate_cei(&parsed?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_cei_order() {
        let steps = [Step::Check, Step::Check, Step::Effect, Step::Interact];
        assert!(validate_cei(&steps).is_ok());
        assert!(cei_ok(&["check", "effect", "interact"]));
        assert!(validate_strs(&["check", "effect", "interact"]).is_ok());
    }

    #[test]
    fn rejects_shuffled_and_empty() {
        assert!(matches!(validate_cei(&[]), Err(CeiErr::EmptyTrace)));
        assert!(matches!(
            validate_cei(&[Step::Effect, Step::Check]),
            Err(CeiErr::OutOfOrder { .. })
        ));
        assert!(!cei_ok(&["interact", "effect", "check"]));
        assert!(matches!(
            validate_cei(&[Step::Interact, Step::Effect]),
            Err(CeiErr::EffectAfterInteraction { .. })
        ));
    }
}
