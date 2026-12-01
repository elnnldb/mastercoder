//! Lab 11-02 — Transit TLS required gate
//!
//! **WHY:** Sensitive data in transit must use TLS (or equivalent).
//! **WORKED EXAMPLE:** http:// denied for confidential; https:// ok.
//! **HARD MODE:** Rebuild URL policy gate.
//! DEFENSIVE ONLY.

/// Local classification enum (same semantics as m10) to keep crates independent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classification {
    Public,
    Internal,
    Confidential,
    Restricted,
}

fn scheme(url: &str) -> &str {
    url.split("://").next().unwrap_or("")
}

pub fn transit_allowed(url: &str, classification: Classification) -> bool {
    let s = scheme(url);
    match classification {
        Classification::Confidential | Classification::Restricted => s == "https",
        _ => s == "http" || s == "https",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_required() {
        assert!(transit_allowed(
            "https://api.example.com/x",
            Classification::Confidential
        ));
        assert!(!transit_allowed(
            "http://api.example.com/x",
            Classification::Confidential
        ));
        assert!(transit_allowed(
            "http://cdn.example.com/a.js",
            Classification::Public
        ));
    }
}
