//! Lab 00-02 — Fail-closed validate
//!
//! **WHY:** Soft-fail ("warn and continue") is how bad certs get accepted.
//! **WORKED EXAMPLE:** Any missing check → Reject; only all-pass → Accept.
//! **HARD MODE:** Wipe; rebuild Decision from CheckResult alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckResult {
    Pass,
    Fail,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Accept,
    Reject,
}

pub fn fail_closed(checks: &[CheckResult]) -> Decision {
    if checks.is_empty() {
        return Decision::Reject;
    }
    if checks.iter().all(|c| *c == CheckResult::Pass) {
        Decision::Accept
    } else {
        Decision::Reject
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pass_accepts() {
        assert_eq!(
            fail_closed(&[CheckResult::Pass, CheckResult::Pass]),
            Decision::Accept
        );
    }

    #[test]
    fn missing_rejects() {
        assert_eq!(
            fail_closed(&[CheckResult::Pass, CheckResult::Missing]),
            Decision::Reject
        );
    }

    #[test]
    fn empty_checks_reject() {
        assert_eq!(fail_closed(&[]), Decision::Reject);
    }
}
