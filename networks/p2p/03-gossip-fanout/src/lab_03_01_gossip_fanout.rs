//! Lab 03-01 — Gossip fanout pick
//!
//! **WHY:** Unbounded fanout melts uplinks.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn pick_fanout(peer_count: usize, max_fanout: usize) -> Result<usize, &'static str> {
    if peer_count == 0 {
        return Err("no-peers");
    }
    if max_fanout == 0 {
        return Err("zero-fanout");
    }
    Ok(peer_count.min(max_fanout))
}

pub fn targets_for_origin(origin_seen: bool, fanout: usize) -> Result<usize, &'static str> {
    if origin_seen {
        return Err("suppress-echo");
    }
    if fanout == 0 {
        return Err("zero-fanout");
    }
    Ok(fanout)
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
    fn caps_fanout() {
        assert_eq!(pick_fanout(100, 6).unwrap(), 6);
        assert_eq!(pick_fanout(3, 6).unwrap(), 3);
    }

    #[test]
    fn echo_suppressed() {
        assert_eq!(targets_for_origin(true, 3), Err("suppress-echo"));
    }

    #[test]
    fn fail_closed() {
        assert!(pick_fanout(0, 3).is_err());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
