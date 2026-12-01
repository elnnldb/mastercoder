//! Lab 13-01 — P2P delivery gate
//!
//! **WHY:** Ship without anti-sybil and framing caps is negligent.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct P2pShipFlags {
    pub node_id: bool,
    pub framing_cap: bool,
    pub reputation: bool,
    pub sybil_gate: bool,
    pub churn: bool,
}

pub fn p2p_gate(f: P2pShipFlags) -> bool {
    f.node_id && f.framing_cap && f.reputation && f.sybil_gate && f.churn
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
    fn all() {
        let f = P2pShipFlags { node_id: true, framing_cap: true, reputation: true, sybil_gate: true, churn: true };
        assert!(p2p_gate(f));
    }

    #[test]
    fn missing() {
        let f = P2pShipFlags { node_id: true, framing_cap: true, reputation: true, sybil_gate: false, churn: true };
        assert!(!p2p_gate(f));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
