//! Lab 11-01 — Memory network connection row
//!
//! **WHY:** Local/remote addr:port rows model socket artifacts from memory.
//! **HARD MODE:** Parse "ip:port" endpoints into ConnRow.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnRow {
    pub proto: String,
    pub local: String,
    pub remote: String,
    pub pid: u32,
    pub state: String,
}

pub fn parse_endpoint(s: &str) -> Option<(String, u16)> {
    let (host, port) = s.rsplit_once(':')?;
    let port: u16 = port.parse().ok()?;
    if host.is_empty() {
        return None;
    }
    Some((host.to_string(), port))
}

pub fn validate_conn(c: &ConnRow) -> bool {
    parse_endpoint(&c.local).is_some()
        && parse_endpoint(&c.remote).is_some()
        && !c.proto.is_empty()
        && c.pid > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints() {
        assert_eq!(parse_endpoint("10.0.0.1:443"), Some(("10.0.0.1".into(), 443)));
        assert!(validate_conn(&ConnRow {
            proto: "tcp".into(),
            local: "127.0.0.1:8080".into(),
            remote: "203.0.113.5:443".into(),
            pid: 99,
            state: "ESTABLISHED".into(),
        }));
    }
}
