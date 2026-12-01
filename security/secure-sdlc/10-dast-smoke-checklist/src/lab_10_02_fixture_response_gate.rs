//! Lab 10-02 — Fixture response header gate
//!
//! **WHY:** CI DAST-smoke loads canned responses and fails on missing headers.
//! **WORKED EXAMPLE:** insecure.http fails; hardened.http passes.
//! **HARD MODE:** Rebuild gate over FixtureResponse list.
//! DEFENSIVE ONLY.

use crate::lab_10_01_security_headers::{checklist_pass, missing_headers};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct FixtureResponse {
    pub name: &'static str,
    pub headers: BTreeMap<String, String>,
}

pub fn fixtures() -> Vec<FixtureResponse> {
    let mut hardened = BTreeMap::new();
    hardened.insert("strict-transport-security".into(), "max-age=31536000".into());
    hardened.insert("content-security-policy".into(), "default-src 'self'".into());
    hardened.insert("x-content-type-options".into(), "nosniff".into());
    hardened.insert("referrer-policy".into(), "no-referrer".into());
    hardened.insert("x-frame-options".into(), "DENY".into());

    let mut insecure = BTreeMap::new();
    insecure.insert("content-type".into(), "text/html".into());

    vec![
        FixtureResponse {
            name: "hardened.http",
            headers: hardened,
        },
        FixtureResponse {
            name: "insecure.http",
            headers: insecure,
        },
    ]
}

pub fn failing_fixtures(fs: &[FixtureResponse]) -> Vec<String> {
    fs.iter()
        .filter(|f| !checklist_pass(&f.headers))
        .map(|f| {
            format!(
                "{}:missing={:?}",
                f.name,
                missing_headers(&f.headers)
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insecure_listed() {
        let fails = failing_fixtures(&fixtures());
        assert!(fails.iter().any(|f| f.starts_with("insecure.http")));
        assert!(!fails.iter().any(|f| f.starts_with("hardened.http")));
    }
}
