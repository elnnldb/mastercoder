//! Lab 00-01 — Perimeter vs host vs app firewall roles
//!
//! **WHY:** Placement drives what you can see and enforce.
//! **WORKED EXAMPLE:** Classify enforcement points by layer.
//! **HARD MODE:** Wipe; rebuild `FirewallRole` + visibility helpers.
//! DEFENSIVE / AUTHORIZED LAB ONLY — no bypass, no real nftables mutation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirewallRole {
    /// Edge / network perimeter appliance.
    Perimeter,
    /// Host-based packet filter (OS).
    Host,
    /// Application / L7 gateway or WAF-like proxy.
    App,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    IpPortProto,
    ProcessSocket,
    HttpFields,
}

pub fn typical_visibility(role: FirewallRole) -> Visibility {
    match role {
        FirewallRole::Perimeter => Visibility::IpPortProto,
        FirewallRole::Host => Visibility::ProcessSocket,
        FirewallRole::App => Visibility::HttpFields,
    }
}

/// Perimeter and host see L3/L4; only App sees HTTP method/path.
pub fn can_enforce_http_path(role: FirewallRole) -> bool {
    matches!(role, FirewallRole::App)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_by_role() {
        assert_eq!(typical_visibility(FirewallRole::Perimeter), Visibility::IpPortProto);
        assert_eq!(typical_visibility(FirewallRole::Host), Visibility::ProcessSocket);
        assert_eq!(typical_visibility(FirewallRole::App), Visibility::HttpFields);
    }

    #[test]
    fn only_app_enforces_http_path() {
        assert!(!can_enforce_http_path(FirewallRole::Perimeter));
        assert!(!can_enforce_http_path(FirewallRole::Host));
        assert!(can_enforce_http_path(FirewallRole::App));
    }
}
