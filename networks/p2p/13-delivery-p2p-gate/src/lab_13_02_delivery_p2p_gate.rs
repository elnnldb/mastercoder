//! Lab 13-02 — P2P ready count
//!
//! **WHY:** Score partial readiness for checklists.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn ready_count(f: crate::lab_13_01_delivery_p2p_gate::P2pShipFlags) -> u8 {
    [f.node_id, f.framing_cap, f.reputation, f.sybil_gate, f.churn]
        .into_iter()
        .filter(|b| *b)
        .count() as u8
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
    use crate::lab_13_01_delivery_p2p_gate::P2pShipFlags;
    use super::*;

    #[test]
    fn counts() {
        let f = P2pShipFlags { node_id: true, framing_cap: true, reputation: false, sybil_gate: true, churn: false };
        assert_eq!(ready_count(f), 3);
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
