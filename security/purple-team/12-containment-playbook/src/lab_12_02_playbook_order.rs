//! Lab 12-02 — Playbook step ordering
//!
//! **WHY:** Typical order: isolate → disable → revoke → block (data policy, not gospel).
//! **WORKED EXAMPLE:** Validate preferred order; compute next incomplete step.
//! **HARD MODE:** Wipe; rebuild order validation.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

use crate::lab_12_01_isolate_disable_revoke::StepKind;

pub fn preferred_order() -> [StepKind; 4] {
    [
        StepKind::IsolateHost,
        StepKind::DisableAccount,
        StepKind::RevokeSession,
        StepKind::BlockIndicator,
    ]
}

pub fn order_rank(k: StepKind) -> usize {
    preferred_order().iter().position(|x| *x == k).unwrap()
}

pub fn is_sorted_by_policy(kinds: &[StepKind]) -> bool {
    kinds.windows(2).all(|w| order_rank(w[0]) <= order_rank(w[1]))
}

pub fn next_incomplete(done: &[StepKind]) -> Option<StepKind> {
    preferred_order()
        .into_iter()
        .find(|k| !done.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_order() {
        assert!(is_sorted_by_policy(&preferred_order()));
        assert!(!is_sorted_by_policy(&[
            StepKind::RevokeSession,
            StepKind::IsolateHost
        ]));
    }

    #[test]
    fn next_step() {
        assert_eq!(next_incomplete(&[]), Some(StepKind::IsolateHost));
        assert_eq!(
            next_incomplete(&[StepKind::IsolateHost, StepKind::DisableAccount]),
            Some(StepKind::RevokeSession)
        );
        assert_eq!(
            next_incomplete(&preferred_order()),
            None
        );
    }
}
