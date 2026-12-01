//! Lab 00-01 — Decentralized trust classes
//!
//! **WHY:** Treating peers as fully trusted causes partition surprises.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustClass {
    Bootstrap,
    Gossip,
    Dht,
    Blocked,
}

pub fn classify_peer(role: &str, banned: bool) -> Option<TrustClass> {
    if banned {
        return Some(TrustClass::Blocked);
    }
    match role {
        "bootstrap" => Some(TrustClass::Bootstrap),
        "gossip" => Some(TrustClass::Gossip),
        "dht" => Some(TrustClass::Dht),
        _ => None,
    }
}

pub fn may_route(class: TrustClass) -> bool {
    matches!(class, TrustClass::Gossip | TrustClass::Dht)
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
    fn maps_roles() {
        assert_eq!(classify_peer("gossip", false), Some(TrustClass::Gossip));
        assert!(may_route(TrustClass::Gossip));
    }

    #[test]
    fn banned_blocked() {
        assert_eq!(classify_peer("dht", true), Some(TrustClass::Blocked));
        assert!(!may_route(TrustClass::Blocked));
    }

    #[test]
    fn unknown_fail_closed() {
        assert!(classify_peer("admin", false).is_none());
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
