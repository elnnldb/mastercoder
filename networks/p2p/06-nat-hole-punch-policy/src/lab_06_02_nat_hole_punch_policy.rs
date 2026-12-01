//! Lab 06-02 — Punch window
//!
//! **WHY:** Punch outside window wastes signaling budget.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn in_punch_window(elapsed_ms: u32, window_ms: u32, attempts: u32, max_attempts: u32) -> bool {
    elapsed_ms <= window_ms && attempts < max_attempts
}

pub fn next_attempt_delay(attempts: u32, base_ms: u32, max_ms: u32) -> Result<u32, &'static str> {
    if base_ms == 0 {
        return Err("zero-base");
    }
    let shift = attempts.min(8);
    let delay = base_ms.saturating_mul(1u32 << shift);
    Ok(delay.min(max_ms))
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
    fn window_ok() {
        assert!(in_punch_window(100, 500, 1, 5));
        assert!(!in_punch_window(600, 500, 1, 5));
    }

    #[test]
    fn backoff_caps() {
        assert_eq!(next_attempt_delay(0, 50, 400).unwrap(), 50);
        assert_eq!(next_attempt_delay(10, 50, 400).unwrap(), 400);
    }

    #[test]
    fn zero_base() {
        assert!(next_attempt_delay(0, 0, 10).is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
