//! Lab 02-01 — SAN DNS / URI
//!
//! **WHY:** Hostname binding lives in SAN, not only CN.
//! **WORKED EXAMPLE:** Match host against DNS SANs; reject if none match.
//! **HARD MODE:** Wipe; rebuild SanEntry + host_matches alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SanEntry {
    Dns(String),
    Uri(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SanError {
    NoMatch,
    EmptyHost,
}

pub fn host_matches(host: &str, sans: &[SanEntry]) -> Result<(), SanError> {
    if host.trim().is_empty() {
        return Err(SanError::EmptyHost);
    }
    let h = host.to_ascii_lowercase();
    for s in sans {
        if let SanEntry::Dns(d) = s {
            if d.to_ascii_lowercase() == h {
                return Ok(());
            }
        }
    }
    Err(SanError::NoMatch)
}

pub fn has_uri_prefix(sans: &[SanEntry], prefix: &str) -> bool {
    sans.iter().any(|s| matches!(s, SanEntry::Uri(u) if u.starts_with(prefix)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_match() {
        let sans = vec![
            SanEntry::Dns("api.example.com".into()),
            SanEntry::Uri("https://api.example.com".into()),
        ];
        assert!(host_matches("api.example.com", &sans).is_ok());
        assert!(has_uri_prefix(&sans, "https://"));
    }

    #[test]
    fn dns_mismatch() {
        let sans = vec![SanEntry::Dns("other.example.com".into())];
        assert_eq!(host_matches("api.example.com", &sans), Err(SanError::NoMatch));
    }
}
