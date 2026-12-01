//! Lab 04-01 — Liveness probe
//!
//! **WHY:** Failed liveness past failureThreshold → restart container.
//! **WORKED EXAMPLE:** Track consecutive failures after initialDelay.
//! **HARD MODE:** Wipe; rebuild liveness state machine.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbeSpec {
    pub initial_delay_secs: u32,
    pub failure_threshold: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LivenessAction {
    Wait,
    Healthy,
    Restart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivenessState {
    pub consecutive_failures: u32,
    pub started_at_secs: u32,
}

impl LivenessState {
    pub fn new(started_at_secs: u32) -> Self {
        Self { consecutive_failures: 0, started_at_secs }
    }
}

pub fn evaluate_liveness(
    now_secs: u32,
    probe_ok: bool,
    spec: ProbeSpec,
    state: &mut LivenessState,
) -> Result<LivenessAction, &'static str> {
    if spec.failure_threshold == 0 {
        return Err("failure_threshold must be > 0");
    }
    if now_secs < state.started_at_secs.saturating_add(spec.initial_delay_secs) {
        return Ok(LivenessAction::Wait);
    }
    if probe_ok {
        state.consecutive_failures = 0;
        return Ok(LivenessAction::Healthy);
    }
    state.consecutive_failures = state.consecutive_failures.saturating_add(1);
    if state.consecutive_failures >= spec.failure_threshold {
        Ok(LivenessAction::Restart)
    } else {
        Ok(LivenessAction::Healthy) // still within threshold budget
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_for_initial_delay() {
        let spec = ProbeSpec { initial_delay_secs: 10, failure_threshold: 3 };
        let mut st = LivenessState::new(0);
        assert_eq!(evaluate_liveness(5, false, spec, &mut st).unwrap(), LivenessAction::Wait);
    }

    #[test]
    fn restarts_after_threshold() {
        let spec = ProbeSpec { initial_delay_secs: 0, failure_threshold: 2 };
        let mut st = LivenessState::new(0);
        assert_eq!(evaluate_liveness(1, false, spec, &mut st).unwrap(), LivenessAction::Healthy);
        assert_eq!(evaluate_liveness(2, false, spec, &mut st).unwrap(), LivenessAction::Restart);
    }

    #[test]
    fn success_resets_failures() {
        let spec = ProbeSpec { initial_delay_secs: 0, failure_threshold: 3 };
        let mut st = LivenessState::new(0);
        evaluate_liveness(1, false, spec, &mut st).unwrap();
        assert_eq!(evaluate_liveness(2, true, spec, &mut st).unwrap(), LivenessAction::Healthy);
        assert_eq!(st.consecutive_failures, 0);
    }
}
