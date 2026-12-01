//! Lab 09-02 — Reputation gate
//!
//! **WHY:** Shipping peers without reputation policy invites abuse.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct RepPolicy {
    pub track: bool,
    pub decay: bool,
    pub ban_threshold: bool,
    pub audit: bool,
}

pub fn rep_ready(p: RepPolicy) -> bool {
    p.track && p.decay && p.ban_threshold && p.audit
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
    fn all_on() {
        let p = RepPolicy { track: true, decay: true, ban_threshold: true, audit: true };
        assert!(rep_ready(p));
    }

    #[test]
    fn missing() {
        let p = RepPolicy { track: true, decay: true, ban_threshold: false, audit: true };
        assert!(!rep_ready(p));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
