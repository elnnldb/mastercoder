//! Lab 12-02 — Membership size cap
//!
//! **WHY:** Membership tables need hard caps.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn admit_peer(current: usize, cap: usize, banned: bool) -> Result<(), &'static str> {
    if banned {
        return Err("banned");
    }
    if cap == 0 {
        return Err("zero-cap");
    }
    if current >= cap {
        return Err("full");
    }
    Ok(())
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
    fn admit() {
        assert!(admit_peer(3, 10, false).is_ok());
    }

    #[test]
    fn full() {
        assert_eq!(admit_peer(10, 10, false), Err("full"));
    }

    #[test]
    fn banned() {
        assert_eq!(admit_peer(1, 10, true), Err("banned"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
