//! Lab 10-01 — HTTP security header checklist
//!
//! **WHY:** DAST smoke checks verify baseline response headers on fixtures.
//! **WORKED EXAMPLE:** Missing CSP → finding; HSTS present → ok.
//! **HARD MODE:** Rebuild required-header set from policy.
//! DEFENSIVE ONLY — fixture responses, no live scanning required.

use std::collections::BTreeMap;

pub fn required_headers() -> &'static [&'static str] {
    &[
        "strict-transport-security",
        "content-security-policy",
        "x-content-type-options",
        "referrer-policy",
        "x-frame-options",
    ]
}

pub fn missing_headers(headers: &BTreeMap<String, String>) -> Vec<&'static str> {
    let lower: BTreeMap<String, String> = headers
        .iter()
        .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
        .collect();
    required_headers()
        .iter()
        .copied()
        .filter(|h| !lower.contains_key(*h))
        .collect()
}

pub fn checklist_pass(headers: &BTreeMap<String, String>) -> bool {
    missing_headers(headers).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> BTreeMap<String, String> {
        let mut m = BTreeMap::new();
        m.insert("Strict-Transport-Security".into(), "max-age=31536000".into());
        m.insert("Content-Security-Policy".into(), "default-src 'self'".into());
        m.insert("X-Content-Type-Options".into(), "nosniff".into());
        m.insert("Referrer-Policy".into(), "no-referrer".into());
        m.insert("X-Frame-Options".into(), "DENY".into());
        m
    }

    #[test]
    fn all_present() {
        assert!(checklist_pass(&good()));
    }

    #[test]
    fn missing_csp() {
        let mut m = good();
        m.remove("Content-Security-Policy");
        let miss = missing_headers(&m);
        assert!(miss.contains(&"content-security-policy"));
        assert!(!checklist_pass(&m));
    }
}
