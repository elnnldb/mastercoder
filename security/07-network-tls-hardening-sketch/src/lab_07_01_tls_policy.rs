//! Lab 07-01 — TLS version/cipher policy
//!
//! **WHY:** Harden TLS: minimum version + approved suites only.
//! **WORKED EXAMPLE:** TLS1.0 rejected; TLS1.3 + AES-GCM ok.
//! **HARD MODE:** Rebuild policy checker.
//! DEFENSIVE ONLY.

use std::collections::HashSet;

const MIN_VERSION: (u32, u32) = (1, 2);

fn approved_suites() -> HashSet<&'static str> {
    HashSet::from([
        "TLS_AES_128_GCM_SHA256",
        "TLS_AES_256_GCM_SHA384",
        "TLS_CHACHA20_POLY1305_SHA256",
        "ECDHE-RSA-AES128-GCM-SHA256",
        "ECDHE-RSA-AES256-GCM-SHA384",
    ])
}

pub fn parse_version(s: &str) -> (u32, u32) {
    let mut t = s.to_ascii_uppercase();
    t = t.replace("TLS", "").replace('V', "");
    let t = t.trim();
    let mut parts = t.split('.');
    let major = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let minor = parts.next().unwrap_or("0").parse().unwrap_or(0);
    (major, minor)
}

pub fn tls_acceptable(version: &str, suite: &str) -> bool {
    parse_version(version) >= MIN_VERSION && approved_suites().contains(suite)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_old() {
        assert!(!tls_acceptable("TLS1.0", "TLS_AES_128_GCM_SHA256"));
    }

    #[test]
    fn accept_modern() {
        assert!(tls_acceptable("TLS1.3", "TLS_AES_128_GCM_SHA256"));
        assert!(!tls_acceptable("TLS1.2", "RC4-MD5"));
    }
}
