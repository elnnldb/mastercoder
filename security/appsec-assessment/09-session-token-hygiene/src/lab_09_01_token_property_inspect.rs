//! Lab 09-01 — Token property inspection (fixture)
//!
//! **WHY:** Review token metadata (exp, algorithm label, audience) from fixtures you author.
//! **WORKED EXAMPLE:** educational claim map — not forging tokens or cracking secrets.
//! **HARD MODE:** Wipe; rebuild claim hygiene checks.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenFixture {
    pub claims: BTreeMap<String, String>,
}

pub fn hygiene_issues(tok: &TokenFixture) -> Vec<&'static str> {
    let mut issues = Vec::new();
    if !tok.claims.contains_key("exp") {
        issues.push("missing exp");
    }
    if !tok.claims.contains_key("aud") {
        issues.push("missing aud");
    }
    match tok.claims.get("alg").map(String::as_str) {
        Some("none") | Some("None") => issues.push("alg none forbidden"),
        None => issues.push("missing alg"),
        Some("HS256") | Some("RS256") | Some("ES256") => {}
        Some(_) => issues.push("unexpected alg"),
    }
    issues
}

pub fn good_fixture() -> TokenFixture {
    let mut claims = BTreeMap::new();
    claims.insert("alg".into(), "RS256".into());
    claims.insert("exp".into(), "1893456000".into());
    claims.insert("aud".into(), "api.example.test".into());
    TokenFixture { claims }
}

pub fn weak_fixture() -> TokenFixture {
    let mut claims = BTreeMap::new();
    claims.insert("alg".into(), "none".into());
    TokenFixture { claims }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_clean() {
        assert!(hygiene_issues(&good_fixture()).is_empty());
    }

    #[test]
    fn weak_flagged() {
        let issues = hygiene_issues(&weak_fixture());
        assert!(issues.contains(&"alg none forbidden"));
        assert!(issues.contains(&"missing exp"));
        assert!(issues.contains(&"missing aud"));
    }
}
