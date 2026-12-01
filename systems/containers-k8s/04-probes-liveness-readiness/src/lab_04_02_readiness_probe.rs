//! Lab 04-02 — Readiness probe
//!
//! **WHY:** Failed readiness removes the pod from Service endpoints (no restart).
//! **WORKED EXAMPLE:** Ready flag flips with threshold; never requests restart.
//! **HARD MODE:** Wipe; rebuild readiness gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadinessSpec {
    pub initial_delay_secs: u32,
    pub failure_threshold: u32,
    pub success_threshold: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadinessState {
    pub ready: bool,
    pub consecutive_failures: u32,
    pub consecutive_successes: u32,
    pub started_at_secs: u32,
}

impl ReadinessState {
    pub fn new(started_at_secs: u32) -> Self {
        Self {
            ready: false,
            consecutive_failures: 0,
            consecutive_successes: 0,
            started_at_secs,
        }
    }
}

pub fn evaluate_readiness(
    now_secs: u32,
    probe_ok: bool,
    spec: ReadinessSpec,
    state: &mut ReadinessState,
) -> Result<bool, &'static str> {
    if spec.failure_threshold == 0 || spec.success_threshold == 0 {
        return Err("thresholds must be > 0");
    }
    if now_secs < state.started_at_secs.saturating_add(spec.initial_delay_secs) {
        state.ready = false;
        return Ok(false);
    }
    if probe_ok {
        state.consecutive_failures = 0;
        state.consecutive_successes = state.consecutive_successes.saturating_add(1);
        if state.consecutive_successes >= spec.success_threshold {
            state.ready = true;
        }
    } else {
        state.consecutive_successes = 0;
        state.consecutive_failures = state.consecutive_failures.saturating_add(1);
        if state.consecutive_failures >= spec.failure_threshold {
            state.ready = false;
        }
    }
    Ok(state.ready)
}

/// Ready pods may receive traffic; not-ready must be excluded from endpoints.
pub fn include_in_endpoints(ready: bool) -> bool {
    ready
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn becomes_ready_after_success_threshold() {
        let spec = ReadinessSpec {
            initial_delay_secs: 0,
            failure_threshold: 1,
            success_threshold: 2,
        };
        let mut st = ReadinessState::new(0);
        assert!(!evaluate_readiness(1, true, spec, &mut st).unwrap());
        assert!(evaluate_readiness(2, true, spec, &mut st).unwrap());
        assert!(include_in_endpoints(st.ready));
    }

    #[test]
    fn failure_removes_from_endpoints() {
        let spec = ReadinessSpec {
            initial_delay_secs: 0,
            failure_threshold: 1,
            success_threshold: 1,
        };
        let mut st = ReadinessState::new(0);
        assert!(evaluate_readiness(1, true, spec, &mut st).unwrap());
        assert!(!evaluate_readiness(2, false, spec, &mut st).unwrap());
        assert!(!include_in_endpoints(st.ready));
    }

    #[test]
    fn delay_keeps_not_ready() {
        let spec = ReadinessSpec {
            initial_delay_secs: 5,
            failure_threshold: 1,
            success_threshold: 1,
        };
        let mut st = ReadinessState::new(0);
        assert!(!evaluate_readiness(3, true, spec, &mut st).unwrap());
    }
}
