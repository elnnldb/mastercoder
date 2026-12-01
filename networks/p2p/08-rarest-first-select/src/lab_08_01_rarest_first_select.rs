//! Lab 08-01 — Rarest piece rank
//!
//! **WHY:** Rarest-first improves piece diversity.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn pick_rarest(counts: &[u32]) -> Result<usize, &'static str> {
    if counts.is_empty() {
        return Err("empty");
    }
    let mut best = 0usize;
    let mut min = u32::MAX;
    for (i, &c) in counts.iter().enumerate() {
        if c < min {
            min = c;
            best = i;
        }
    }
    Ok(best)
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
    fn picks_min() {
        assert_eq!(pick_rarest(&[3, 1, 2]).unwrap(), 1);
    }

    #[test]
    fn empty_fail() {
        assert!(pick_rarest(&[]).is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
