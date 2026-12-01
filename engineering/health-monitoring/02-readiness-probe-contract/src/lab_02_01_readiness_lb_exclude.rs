//! Lab 02-01 — Readiness fail → remove from LB
//!
//! **WHY:** Unready instances must not receive traffic; do not restart.
//! **WORKED EXAMPLE:** ready flag drives LB membership.
//! **HARD MODE:** Wipe; rebuild include_in_lb.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LbMembership {
    Included,
    Excluded,
}

pub fn include_in_lb(ready: bool) -> LbMembership {
    if ready {
        LbMembership::Included
    } else {
        LbMembership::Excluded
    }
}

pub fn readiness_requests_restart() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_included() {
        assert_eq!(include_in_lb(true), LbMembership::Included);
    }

    #[test]
    fn not_ready_excluded() {
        assert_eq!(include_in_lb(false), LbMembership::Excluded);
    }

    #[test]
    fn never_restart_from_readiness() {
        assert!(!readiness_requests_restart());
    }
}
