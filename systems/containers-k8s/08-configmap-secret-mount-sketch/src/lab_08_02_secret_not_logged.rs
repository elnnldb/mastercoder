//! Lab 08-02 — Secret not logged
//!
//! **WHY:** Secret values must never appear in logs or debug dumps.
//! **WORKED EXAMPLE:** Redact secret keys when formatting events.
//! **HARD MODE:** Wipe; rebuild redact + assert no leakage.
//! **SAFETY:** Defensive redaction only — no credential theft content.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Secret {
    pub name: String,
    pub data: BTreeMap<String, String>,
}

const REDACTED: &str = "***";

pub fn secret_log_line(secret_name: &str, key: &str) -> String {
    format!("secret={secret_name} key={key} value={REDACTED}")
}

pub fn format_event(fields: &BTreeMap<String, String>, secret_keys: &[&str]) -> String {
    let mut parts = Vec::new();
    for (k, v) in fields {
        let val = if secret_keys.iter().any(|s| s == k) {
            REDACTED
        } else {
            v.as_str()
        };
        parts.push(format!("{k}={val}"));
    }
    parts.join(" ")
}

pub fn contains_secret_value(log: &str, secret: &Secret) -> bool {
    secret.data.values().any(|v| !v.is_empty() && log.contains(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_line_never_includes_value() {
        let line = secret_log_line("db", "password");
        assert!(line.contains("***"));
        assert!(!line.contains("s3cret"));
    }

    #[test]
    fn format_redacts_secret_keys() {
        let mut fields = BTreeMap::new();
        fields.insert("user".into(), "alice".into());
        fields.insert("password".into(), "hunter2".into());
        let log = format_event(&fields, &["password"]);
        assert!(log.contains("user=alice"));
        assert!(log.contains("password=***"));
        assert!(!log.contains("hunter2"));
    }

    #[test]
    fn detect_leakage() {
        let mut data = BTreeMap::new();
        data.insert("token".into(), "tok-abc".into());
        let s = Secret { name: "t".into(), data };
        assert!(contains_secret_value("token=tok-abc", &s));
        assert!(!contains_secret_value(&secret_log_line("t", "token"), &s));
    }
}
