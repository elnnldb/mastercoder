//! Lab 08-02 — Peer rarity score
//!
//! **WHY:** Prefer peers offering rare pieces.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn peer_score(rare_counts: &[u32]) -> Result<u32, &'static str> {
    if rare_counts.is_empty() {
        return Err("empty");
    }
    let mut score = 0u32;
    for &c in rare_counts {
        if c == 0 {
            score = score.saturating_add(10);
        } else if c < 3 {
            score = score.saturating_add(5);
        }
    }
    Ok(score)
}

pub fn choose_peer(scores: &[u32]) -> Result<usize, &'static str> {
    if scores.is_empty() {
        return Err("empty");
    }
    let mut best = 0usize;
    let mut hi = 0u32;
    for (i, &s) in scores.iter().enumerate() {
        if s > hi {
            hi = s;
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
    fn scores_rarity() {
        assert!(peer_score(&[0, 5]).unwrap() > peer_score(&[5, 5]).unwrap());
    }

    #[test]
    fn choose_best() {
        assert_eq!(choose_peer(&[1, 9, 3]).unwrap(), 1);
    }

    #[test]
    fn fail_empty() {
        assert!(choose_peer(&[]).is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
