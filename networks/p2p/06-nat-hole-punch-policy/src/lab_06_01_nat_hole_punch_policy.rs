//! Lab 06-01 — NAT class policy
//!
//! **WHY:** Wrong NAT class breaks punch expectations.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatClass {
    Open,
    Restricted,
    Symmetric,
    Unknown,
}

pub fn classify_nat(desc: &str) -> Option<NatClass> {
    match desc {
        "open" => Some(NatClass::Open),
        "restricted" => Some(NatClass::Restricted),
        "symmetric" => Some(NatClass::Symmetric),
        "unknown" => Some(NatClass::Unknown),
        _ => None,
    }
}

pub fn punch_allowed(class: NatClass) -> bool {
    matches!(class, NatClass::Open | NatClass::Restricted)
}


/// Operator hint for fail-closed error codes (façade only).
pub fn hint_for(code: &str) -> &'static str {
    match code {
        "empty" | "zero-cap" | "too-many" | "too-long" | "short" | "truncated" => "check-input-bounds",
        "flood" | "stale" | "banned" | "sybil" | "low-diversity" => "deny-peer",
        "oversize" | "bucket-full" | "full" | "at-cap" => "enforce-cap",
        _ => "unknown-fail-closed",
    }
}

pub fn deny_unknown_hint(code: &str) -> bool {
    hint_for(code) == "unknown-fail-closed"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_restricted() {
        assert!(punch_allowed(NatClass::Restricted));
    }

    #[test]
    fn blocks_symmetric() {
        assert!(!punch_allowed(NatClass::Symmetric));
    }

    #[test]
    fn unknown_fail_closed() {
        assert!(classify_nat("weird").is_none());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
