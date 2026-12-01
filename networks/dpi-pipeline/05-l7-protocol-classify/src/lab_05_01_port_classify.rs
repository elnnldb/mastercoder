//! Lab 05-01 — Well-known port → Proto
//!
//! **WHY:** First-pass L7 classify often uses destination port.
//! **WORKED EXAMPLE:** Map 80/443/53 → Http/Tls/Dns.
//! **HARD MODE:** Wipe; rebuild `classify_port`.
//! AUTHORIZED LAB ONLY — defensive classify.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proto {
    Http,
    Tls,
    Dns,
    Unknown,
}

pub fn classify_port(dst_port: u16) -> Proto {
    match dst_port {
        80 | 8080 => Proto::Http,
        443 | 8443 => Proto::Tls,
        53 => Proto::Dns,
        _ => Proto::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn well_known() {
        assert_eq!(classify_port(80), Proto::Http);
        assert_eq!(classify_port(443), Proto::Tls);
        assert_eq!(classify_port(53), Proto::Dns);
        assert_eq!(classify_port(12345), Proto::Unknown);
    }
}
