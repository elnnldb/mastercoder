//! Lab 07-02 — Hostname verify sketch
//!
//! **WHY:** TLS without hostname checks enables MITM.
//! **WORKED EXAMPLE:** api.example.com matches *.example.com.
//! **HARD MODE:** Rebuild matcher; no partial suffix tricks.
//! DEFENSIVE ONLY.

pub fn hostname_matches(cert_name: &str, host: &str) -> bool {
    let cert_name = cert_name.to_ascii_lowercase().trim_end_matches('.').to_string();
    let host = host.to_ascii_lowercase().trim_end_matches('.').to_string();
    if let Some(suffix) = cert_name.strip_prefix('*') {
        // suffix like .example.com
        if !host.ends_with(suffix) {
            return false;
        }
        let left = &host[..host.len() - suffix.len()];
        !left.is_empty() && !left.contains('.')
    } else {
        cert_name == host
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact() {
        assert!(hostname_matches("api.example.com", "api.example.com"));
        assert!(!hostname_matches("api.example.com", "evil.com"));
    }

    #[test]
    fn wildcard() {
        assert!(hostname_matches("*.example.com", "api.example.com"));
        assert!(!hostname_matches("*.example.com", "a.b.example.com"));
        assert!(!hostname_matches("*.example.com", "example.com"));
    }
}
