//! Lab 07-02 — Bitfield completeness
//!
//! **WHY:** Claiming completion without bits is inconsistent.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn complete_ratio(have: usize, total: usize) -> Result<f64, &'static str> {
    if total == 0 {
        return Err("zero-total");
    }
    if have > total {
        return Err("have-overflow");
    }
    Ok(have as f64 / total as f64)
}

pub fn may_seed(ratio: f64, min_seed: f64) -> bool {
    ratio >= min_seed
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
    fn ratio() {
        assert!((complete_ratio(8, 10).unwrap() - 0.8).abs() < 1e-6);
        assert!(may_seed(0.95, 0.9));
    }

    #[test]
    fn overflow() {
        assert_eq!(complete_ratio(11, 10), Err("have-overflow"));
    }

    #[test]
    fn zero_total() {
        assert_eq!(complete_ratio(0, 0), Err("zero-total"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
