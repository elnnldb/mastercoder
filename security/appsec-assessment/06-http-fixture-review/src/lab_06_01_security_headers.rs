//! Lab 06-01 — Security header review (fixture responses)
//!
//! **WHY:** Defensive detection of missing headers on YOUR fixture HTTP responses.
//! **WORKED EXAMPLE:** require CSP, HSTS, X-Content-Type-Options, X-Frame-Options.
//! **HARD MODE:** Wipe; rebuild header checker.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpFixtureResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
}

pub const REQUIRED_SECURITY_HEADERS: &[&str] = &[
    "content-security-policy",
    "strict-transport-security",
    "x-content-type-options",
    "x-frame-options",
];

pub fn header_names_lower(resp: &HttpFixtureResponse) -> Vec<String> {
    resp.headers
        .iter()
        .map(|(k, _)| k.to_lowercase())
        .collect()
}

pub fn missing_security_headers(resp: &HttpFixtureResponse) -> Vec<&'static str> {
    let names = header_names_lower(resp);
    REQUIRED_SECURITY_HEADERS
        .iter()
        .copied()
        .filter(|h| !names.iter().any(|n| n == h))
        .collect()
}

pub fn weak_fixture() -> HttpFixtureResponse {
    HttpFixtureResponse {
        status: 200,
        headers: vec![
            ("Content-Type".into(), "text/html".into()),
            ("Server".into(), "toy/0.1".into()),
        ],
    }
}

pub fn hardened_fixture() -> HttpFixtureResponse {
    HttpFixtureResponse {
        status: 200,
        headers: vec![
            ("Content-Type".into(), "text/html".into()),
            ("Content-Security-Policy".into(), "default-src 'self'".into()),
            ("Strict-Transport-Security".into(), "max-age=31536000".into()),
            ("X-Content-Type-Options".into(), "nosniff".into()),
            ("X-Frame-Options".into(), "DENY".into()),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weak_missing_all() {
        let m = missing_security_headers(&weak_fixture());
        assert_eq!(m.len(), 4);
    }

    #[test]
    fn hardened_none_missing() {
        assert!(missing_security_headers(&hardened_fixture()).is_empty());
    }
}
