//! Lab 00-01 — Fail-closed wire protocol family
//!
//! **WHY:** Ambiguous protocol labels bypass segmentation and logging.
//! **HARD MODE:** Wipe; rebuild `classify_wire_family`.
//! Host façade — no live sockets.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireFamily {
    AuthAccounting,
    EncapOverlay,
    NamePrivacy,
    DirectoryFs,
    ControlPlane,
}

pub fn classify_wire_family(label: &str) -> Option<WireFamily> {
    match label.to_ascii_lowercase().as_str() {
        "radius" | "diameter" | "tacacs+" => Some(WireFamily::AuthAccounting),
        "vxlan" | "geneve" | "gre" => Some(WireFamily::EncapOverlay),
        "doh" | "dot" | "dns-tcp" => Some(WireFamily::NamePrivacy),
        "ldap" | "smb" | "nfs" => Some(WireFamily::DirectoryFs),
        "netconf" | "restconf" | "acme" => Some(WireFamily::ControlPlane),
        _ => None,
    }
}

pub fn requires_length_cap(f: WireFamily) -> bool {
    matches!(
        f,
        WireFamily::AuthAccounting
            | WireFamily::EncapOverlay
            | WireFamily::NamePrivacy
            | WireFamily::DirectoryFs
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_radius() {
        assert_eq!(
            classify_wire_family("RADIUS"),
            Some(WireFamily::AuthAccounting)
        );
        assert!(requires_length_cap(WireFamily::AuthAccounting));
    }

    #[test]
    fn overlay_family() {
        assert_eq!(classify_wire_family("vxlan"), Some(WireFamily::EncapOverlay));
    }

    #[test]
    fn unknown_fail_closed() {
        assert!(classify_wire_family("mystery").is_none());
    }
}
