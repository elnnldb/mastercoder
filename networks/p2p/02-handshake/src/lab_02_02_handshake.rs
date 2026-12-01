//! Lab 02-02 — Capability bitmask
//!
//! **WHY:** Capability negotiation must reject unknown critical bits.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub const CAP_DHT: u16 = 1;
pub const CAP_GOSSIP: u16 = 2;
pub const CAP_BITFIELD: u16 = 4;

pub fn negotiate(ours: u16, theirs: u16, required: u16) -> Result<u16, &'static str> {
    if theirs == 0 {
        return Err("no-caps");
    }
    let shared = ours & theirs;
    if shared & required != required {
        return Err("missing-required");
    }
    Ok(shared)
}

pub fn supports(shared: u16, cap: u16) -> bool {
    shared & cap == cap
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
    fn negotiates_shared() {
        let s = negotiate(CAP_DHT | CAP_GOSSIP, CAP_GOSSIP | CAP_BITFIELD, CAP_GOSSIP).unwrap();
        assert!(supports(s, CAP_GOSSIP));
        assert!(!supports(s, CAP_BITFIELD));
    }

    #[test]
    fn missing_required() {
        assert_eq!(
            negotiate(CAP_DHT, CAP_BITFIELD, CAP_GOSSIP),
            Err("missing-required")
        );
    }

    #[test]
    fn zero_theirs() {
        assert_eq!(negotiate(7, 0, 1), Err("no-caps"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
