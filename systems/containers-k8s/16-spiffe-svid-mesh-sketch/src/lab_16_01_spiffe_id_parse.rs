//! Lab 16-01 — SPIFFE ID parse
//! WHY: Identity strings must be strict; garbage fails closed.
//! WORKED EXAMPLE: spiffe://example.org/ns/default/sa/api
//! HARD MODE: Wipe; reject path traversal.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpiffeId {
    pub trust_domain: String,
    pub path: String,
}

pub fn parse_spiffe(s: &str) -> Option<SpiffeId> {
    let rest = s.strip_prefix("spiffe://")?;
    let (td, path) = rest.split_once('/')?;
    if td.is_empty() || path.is_empty() || path.contains("..") {
        return None;
    }
    Some(SpiffeId { trust_domain: td.into(), path: path.into() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok() {
        let id = parse_spiffe("spiffe://example.org/ns/default/sa/api").unwrap();
        assert_eq!(id.trust_domain, "example.org");
        assert_eq!(id.path, "ns/default/sa/api");
    }
    #[test]
    fn deny_dots() {
        assert!(parse_spiffe("spiffe://example.org/../evil").is_none());
    }
}
