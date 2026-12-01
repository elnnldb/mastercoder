//! Lab 11-02 — Eclipse diversity gate
//!
//! **WHY:** Neighborhood must include diverse prefix buckets.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn eclipse_ok(buckets: &[u8], min_buckets: usize) -> Result<(), &'static str> {
    if min_buckets == 0 {
        return Err("zero-min");
    }
    let uniq: std::collections::HashSet<u8> = buckets.iter().copied().collect();
    if uniq.len() < min_buckets {
        return Err("low-diversity");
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
    fn diverse() {
        assert!(eclipse_ok(&[1, 2, 3], 3).is_ok());
    }

    #[test]
    fn low() {
        assert_eq!(eclipse_ok(&[1, 1, 2], 3), Err("low-diversity"));
    }

    #[test]
    fn zero_min() {
        assert_eq!(eclipse_ok(&[1], 0), Err("zero-min"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
