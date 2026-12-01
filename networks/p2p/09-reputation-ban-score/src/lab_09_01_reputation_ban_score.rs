//! Lab 09-01 — Ban score decay
//!
//! **WHY:** Stale scores must decay or peers stay banned forever.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn apply_event(score: i32, bad: bool, good: bool) -> Result<i32, &'static str> {
    if bad && good {
        return Err("conflict");
    }
    if bad {
        return Ok(score.saturating_sub(10));
    }
    if good {
        return Ok(score.saturating_add(2).min(100));
    }
    Ok(score)
}

pub fn should_ban(score: i32, threshold: i32) -> bool {
    score < threshold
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
    fn bad_drops() {
        assert_eq!(apply_event(50, true, false).unwrap(), 40);
        assert!(should_ban(5, 10));
    }

    #[test]
    fn good_clamped() {
        assert_eq!(apply_event(99, false, true).unwrap(), 100);
    }

    #[test]
    fn conflict() {
        assert!(apply_event(10, true, true).is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
