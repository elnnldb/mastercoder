//! Lab 00-02 — Partial membership quorum
//!
//! **WHY:** Assuming full mesh membership breaks under churn.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn partial_quorum(known: u32, suspect: u32, min_live: u32) -> bool {
    if known == 0 {
        return false;
    }
    let live = known.saturating_sub(suspect);
    live >= min_live && suspect * 2 < known
}

pub fn membership_health(known: u32, suspect: u32) -> &'static str {
    if known == 0 {
        return "empty";
    }
    let ratio = suspect as f64 / known as f64;
    if ratio > 0.5 {
        "critical"
    } else if ratio > 0.25 {
        "degraded"
    } else {
        "healthy"
    }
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
    fn quorum_ok() {
        assert!(partial_quorum(10, 2, 5));
        assert_eq!(membership_health(10, 2), "healthy");
    }

    #[test]
    fn quorum_fail() {
        assert!(!partial_quorum(10, 6, 5));
        assert_eq!(membership_health(10, 6), "critical");
    }

    #[test]
    fn empty_fail_closed() {
        assert!(!partial_quorum(0, 0, 1));
        assert_eq!(membership_health(0, 0), "empty");
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
