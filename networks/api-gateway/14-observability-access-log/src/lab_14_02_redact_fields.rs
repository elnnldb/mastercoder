//! Lab 14-02 — Redact sensitive fields
//!
//! **WHY:** Access logs must not leak Authorization / cookies / tokens.
//! **WORKED EXAMPLE:** Redact named headers to `[REDACTED]`.
//! **HARD MODE:** Wipe; rebuild redactor.

use std::collections::BTreeMap;

pub type Headers = BTreeMap<String, String>;

const SENSITIVE: &[&str] = &["authorization", "cookie", "set-cookie", "x-api-key"];

pub fn redact(headers: &Headers) -> Headers {
    let mut out = Headers::new();
    for (k, v) in headers {
        let key = k.to_ascii_lowercase();
        if SENSITIVE.contains(&key.as_str()) {
            out.insert(key, "[REDACTED]".into());
        } else {
            out.insert(key, v.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_secrets() {
        let mut h = Headers::new();
        h.insert("Authorization".into(), "Bearer secret".into());
        h.insert("X-Request-Id".into(), "1".into());
        let r = redact(&h);
        assert_eq!(r.get("authorization").unwrap(), "[REDACTED]");
        assert_eq!(r.get("x-request-id").unwrap(), "1");
    }
}
