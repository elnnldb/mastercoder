//! Lab 14-01 — DropReason taxonomy
//!
//! **WHY:** Backpressure without reasons hides loss modes.
//! **WORKED EXAMPLE:** Enumerate explicit drop reasons.
//! **HARD MODE:** Wipe; rebuild `DropReason` + labels.
//! AUTHORIZED LAB ONLY — never silent drops.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DropReason {
    RingFull,
    Oversize,
    Truncated,
    PolicyDeny,
    AuthMissing,
}

pub fn reason_label(r: DropReason) -> &'static str {
    match r {
        DropReason::RingFull => "ring_full",
        DropReason::Oversize => "oversize",
        DropReason::Truncated => "truncated",
        DropReason::PolicyDeny => "policy_deny",
        DropReason::AuthMissing => "auth_missing",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_explicit() {
        assert_eq!(reason_label(DropReason::RingFull), "ring_full");
        assert_eq!(reason_label(DropReason::AuthMissing), "auth_missing");
    }
}
