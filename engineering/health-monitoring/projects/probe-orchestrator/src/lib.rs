//! Probe orchestrator — startup → readiness → liveness.
//! FIDELITY: host façade; not a real kubelet.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbeSpec {
    pub initial_delay_secs: u32,
    pub failure_threshold: u32,
    pub success_threshold: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Starting,
    Serving,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Orchestrator {
    pub phase: Phase,
    pub started_at: u32,
    pub startup_grace_secs: u32,
    pub ready: bool,
    pub live_failures: u32,
    pub ready_successes: u32,
    pub ready_failures: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickResult {
    Starting,
    Ready { included_in_lb: bool },
    Restart,
}

impl Orchestrator {
    pub fn new(started_at: u32, startup_grace_secs: u32) -> Self {
        Self {
            phase: Phase::Starting,
            started_at,
            startup_grace_secs,
            ready: false,
            live_failures: 0,
            ready_successes: 0,
            ready_failures: 0,
        }
    }

    pub fn tick(
        &mut self,
        now: u32,
        startup_ok: bool,
        ready_ok: bool,
        live_ok: bool,
        ready_spec: ProbeSpec,
        live_spec: ProbeSpec,
    ) -> Result<TickResult, &'static str> {
        if ready_spec.failure_threshold == 0
            || ready_spec.success_threshold == 0
            || live_spec.failure_threshold == 0
        {
            return Err("thresholds must be > 0");
        }

        if self.phase == Phase::Starting {
            if startup_ok {
                self.phase = Phase::Serving;
            } else if now < self.started_at.saturating_add(self.startup_grace_secs) {
                return Ok(TickResult::Starting);
            } else {
                return Ok(TickResult::Restart);
            }
        }

        // readiness
        if ready_ok {
            self.ready_failures = 0;
            self.ready_successes = self.ready_successes.saturating_add(1);
            if self.ready_successes >= ready_spec.success_threshold {
                self.ready = true;
            }
        } else {
            self.ready_successes = 0;
            self.ready_failures = self.ready_failures.saturating_add(1);
            if self.ready_failures >= ready_spec.failure_threshold {
                self.ready = false;
            }
        }

        // liveness (only when serving)
        if live_ok {
            self.live_failures = 0;
        } else {
            self.live_failures = self.live_failures.saturating_add(1);
            if self.live_failures >= live_spec.failure_threshold {
                return Ok(TickResult::Restart);
            }
        }

        Ok(TickResult::Ready {
            included_in_lb: self.ready,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn specs() -> (ProbeSpec, ProbeSpec) {
        (
            ProbeSpec {
                initial_delay_secs: 0,
                failure_threshold: 1,
                success_threshold: 1,
            },
            ProbeSpec {
                initial_delay_secs: 0,
                failure_threshold: 2,
                success_threshold: 1,
            },
        )
    }

    #[test]
    fn startup_grace_defers() {
        let mut o = Orchestrator::new(0, 30);
        let (r, l) = specs();
        assert_eq!(
            o.tick(10, false, false, false, r, l).unwrap(),
            TickResult::Starting
        );
    }

    #[test]
    fn readiness_excludes_without_restart() {
        let mut o = Orchestrator::new(0, 0);
        let (r, l) = specs();
        let t = o.tick(1, true, true, true, r, l).unwrap();
        assert_eq!(t, TickResult::Ready { included_in_lb: true });
        let t = o.tick(2, true, false, true, r, l).unwrap();
        assert_eq!(t, TickResult::Ready { included_in_lb: false });
    }

    #[test]
    fn liveness_restarts_after_threshold() {
        let mut o = Orchestrator::new(0, 0);
        let (r, l) = specs();
        o.tick(1, true, true, true, r, l).unwrap();
        assert!(matches!(
            o.tick(2, true, true, false, r, l).unwrap(),
            TickResult::Ready { .. }
        ));
        assert_eq!(
            o.tick(3, true, true, false, r, l).unwrap(),
            TickResult::Restart
        );
    }
}
