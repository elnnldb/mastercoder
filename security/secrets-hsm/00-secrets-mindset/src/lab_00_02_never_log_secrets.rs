//! Lab 00-02 — Never log secrets
//!
//! **WHY:** Secrets in logs are a top incident class.
//! **WORKED EXAMPLE:** redact known secret field names before emit.
//! **HARD MODE:** Wipe; rebuild redactor from field allowlist alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::BTreeMap;

const SENSITIVE: &[&str] = &["password", "token", "api_key", "secret", "private_key"];

pub fn redact_fields(fields: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (k, v) in fields {
        let key = k.to_ascii_lowercase();
        if SENSITIVE.iter().any(|s| key == *s || key.contains(s)) {
            out.insert(k.clone(), "***".into());
        } else {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

pub fn safe_to_log(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    !SENSITIVE.iter().any(|s| k == *s || k.contains(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_token() {
        let mut m = BTreeMap::new();
        m.insert("user".into(), "alice".into());
        m.insert("api_key".into(), "sk-live-xxx".into());
        let out = redact_fields(&m);
        assert_eq!(out.get("user").map(String::as_str), Some("alice"));
        assert_eq!(out.get("api_key").map(String::as_str), Some("***"));
    }

    #[test]
    fn private_key_not_safe() {
        assert!(!safe_to_log("private_key"));
        assert!(safe_to_log("request_id"));
    }
}
