//! Lab 09-02 — Cipher suite policy as data
//!
//! **WHY:** Terminate policies declare allowed cipher suite IDs.
//! **WORKED EXAMPLE:** Intersect offered vs allowed suites (strings).
//! **HARD MODE:** Wipe; rebuild `select_cipher`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — policy data, not TLS handshake code.

#[derive(Debug, Clone)]
pub struct CipherPolicy {
    pub allowed: Vec<String>,
    pub prefer_order: bool,
}

/// If prefer_order, pick first allowed that client offered; else first offered in allowlist.
pub fn select_cipher(policy: &CipherPolicy, offered: &[String]) -> Option<String> {
    if policy.prefer_order {
        for a in &policy.allowed {
            if offered.iter().any(|o| o == a) {
                return Some(a.clone());
            }
        }
        None
    } else {
        offered.iter().find(|o| policy.allowed.iter().any(|a| a == *o)).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_server_order() {
        let p = CipherPolicy {
            allowed: vec![
                "TLS_AES_256_GCM_SHA384".into(),
                "TLS_AES_128_GCM_SHA256".into(),
            ],
            prefer_order: true,
        };
        let offered = vec![
            "TLS_AES_128_GCM_SHA256".into(),
            "TLS_AES_256_GCM_SHA384".into(),
        ];
        assert_eq!(
            select_cipher(&p, &offered).as_deref(),
            Some("TLS_AES_256_GCM_SHA384")
        );
    }

    #[test]
    fn none_when_no_overlap() {
        let p = CipherPolicy {
            allowed: vec!["TLS_AES_256_GCM_SHA384".into()],
            prefer_order: false,
        };
        let offered = vec!["TLS_CHACHA20_POLY1305_SHA256".into()];
        assert!(select_cipher(&p, &offered).is_none());
    }
}
