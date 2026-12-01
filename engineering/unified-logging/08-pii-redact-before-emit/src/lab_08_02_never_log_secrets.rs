//! Lab 08-02 — Never log secrets
//!
//! **WHY:** password/token/api_key values must be stripped.
//! **WORKED EXAMPLE:** redact_secrets replaces known secret keys.
//! **HARD MODE:** Wipe; rebuild redact_secrets.
//! **FIDELITY:** Key-name based secret scrub sketch.
//! **SAFETY:** Defense only — never log secrets.

const SECRET_KEYS: &[&str] = &["password", "token", "api_key", "secret", "authorization"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub key: String,
    pub value: String,
}

pub fn is_secret_key(key: &str) -> bool {
    let k = key.to_ascii_lowercase();
    SECRET_KEYS.iter().any(|s| k == *s || k.ends_with(&format!("_{s}")) || k.ends_with(s))
}

pub fn redact_secrets(fields: &[Field]) -> Vec<Field> {
    fields
        .iter()
        .map(|f| {
            if is_secret_key(&f.key) {
                Field {
                    key: f.key.clone(),
                    value: "[REDACTED]".into(),
                }
            } else {
                f.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_password_and_api_key() {
        let fields = vec![
            Field { key: "user".into(), value: "ada".into() },
            Field { key: "password".into(), value: "s3cret".into() },
            Field { key: "api_key".into(), value: "sk-live".into() },
        ];
        let out = redact_secrets(&fields);
        assert_eq!(out[0].value, "ada");
        assert_eq!(out[1].value, "[REDACTED]");
        assert_eq!(out[2].value, "[REDACTED]");
        assert!(!out.iter().any(|f| f.value.contains("s3cret") || f.value.contains("sk-live")));
    }
}
