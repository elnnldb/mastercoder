//! Lab 12-01 — Stale peer eviction
//!
//! **WHY:** Heartbeats must evict stale peers.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn is_stale(last_seen_ms: u32, now_ms: u32, ttl_ms: u32) -> bool {
    now_ms.saturating_sub(last_seen_ms) > ttl_ms
}

pub fn evict_if_stale(last_seen_ms: u32, now_ms: u32, ttl_ms: u32) -> Result<(), &'static str> {
    if ttl_ms == 0 {
        return Err("zero-ttl");
    }
    if is_stale(last_seen_ms, now_ms, ttl_ms) {
        return Err("stale");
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
    fn fresh() {
        assert!(evict_if_stale(100, 150, 100).is_ok());
    }

    #[test]
    fn stale() {
        assert_eq!(evict_if_stale(100, 250, 100), Err("stale"));
    }

    #[test]
    fn zero_ttl() {
        assert_eq!(evict_if_stale(1, 2, 0), Err("zero-ttl"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
