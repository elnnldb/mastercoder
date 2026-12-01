//! Lab 01-01 — Liveness fail → restart action
//!
//! **WHY:** Stuck process needs restart, not more traffic.
//! **WORKED EXAMPLE:** Probe outcome maps to Restart vs Healthy.
//! **HARD MODE:** Wipe; rebuild action mapping.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeOutcome {
    Ok,
    Fail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LivenessAction {
    Healthy,
    Restart,
}

pub fn liveness_action(outcome: ProbeOutcome, past_threshold: bool) -> LivenessAction {
    match (outcome, past_threshold) {
        (ProbeOutcome::Fail, true) => LivenessAction::Restart,
        _ => LivenessAction::Healthy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_past_threshold_restarts() {
        assert_eq!(
            liveness_action(ProbeOutcome::Fail, true),
            LivenessAction::Restart
        );
    }

    #[test]
    fn ok_never_restarts() {
        assert_eq!(
            liveness_action(ProbeOutcome::Ok, true),
            LivenessAction::Healthy
        );
    }

    #[test]
    fn fail_before_threshold_stays_healthy() {
        assert_eq!(
            liveness_action(ProbeOutcome::Fail, false),
            LivenessAction::Healthy
        );
    }
}
