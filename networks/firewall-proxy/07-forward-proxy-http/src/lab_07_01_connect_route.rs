//! Lab 07-01 — CONNECT method routing sketch
//!
//! **WHY:** Forward proxies tunnel HTTPS via CONNECT host:port.
//! **WORKED EXAMPLE:** Parse CONNECT target and ACL-check destination.
//! **HARD MODE:** Wipe; rebuild `parse_connect_target` + `connect_allowed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — routing sketch, not a live proxy.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectTarget {
    pub host: String,
    pub port: u16,
}

pub fn parse_connect_target(authority: &str) -> Option<ConnectTarget> {
    let (host, port_s) = authority.rsplit_once(':')?;
    let port: u16 = port_s.parse().ok()?;
    if host.is_empty() {
        return None;
    }
    Some(ConnectTarget {
        host: host.to_string(),
        port,
    })
}

pub fn connect_allowed(allowed_ports: &[u16], target: &ConnectTarget) -> bool {
    allowed_ports.contains(&target.port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_authority() {
        let t = parse_connect_target("example.com:443").unwrap();
        assert_eq!(t.host, "example.com");
        assert_eq!(t.port, 443);
    }

    #[test]
    fn port_acl() {
        let t = parse_connect_target("example.com:443").unwrap();
        assert!(connect_allowed(&[443, 8443], &t));
        assert!(!connect_allowed(&[80], &t));
    }
}
