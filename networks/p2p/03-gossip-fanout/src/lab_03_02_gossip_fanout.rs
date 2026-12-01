//! Lab 03-02 — TTL decay
//!
//! **WHY:** TTL bounds gossip propagation.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn decrement_ttl(ttl: u8, min_ttl: u8) -> Result<u8, &'static str> {
    if ttl == 0 {
        return Err("expired");
    }
    if ttl <= min_ttl {
        return Err("below-min");
    }
    Ok(ttl - 1)
}

pub fn should_forward(ttl: u8, already_seen: bool) -> bool {
    !already_seen && ttl > 0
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
    fn decrements() {
        assert_eq!(decrement_ttl(5, 1).unwrap(), 4);
    }

    #[test]
    fn stops_at_min() {
        assert_eq!(decrement_ttl(1, 1), Err("below-min"));
        assert_eq!(decrement_ttl(0, 0), Err("expired"));
    }

    #[test]
    fn forward_rules() {
        assert!(should_forward(2, false));
        assert!(!should_forward(2, true));
        assert!(!should_forward(0, false));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
