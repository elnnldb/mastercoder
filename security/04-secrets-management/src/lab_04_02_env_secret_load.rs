//! Lab 04-02 — Env secret load (no leak)
//!
//! **WHY:** Load secrets from env; never echo them in errors.
//! **WORKED EXAMPLE:** missing KEY → error without value dump.
//! **HARD MODE:** Rebuild loader with safe error messages.
//! DEFENSIVE ONLY.

use std::collections::HashMap;
use std::fmt;

#[derive(Clone)]
pub struct Secret {
    pub name: String,
    value: String,
}

impl Secret {
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Secret(name={:?}, value=***)", self.name)
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "***")
    }
}

#[derive(Debug)]
pub struct SecretLoadError(pub String);

pub fn load_secret(name: &str, env: &HashMap<String, String>) -> Result<Secret, SecretLoadError> {
    match env.get(name) {
        Some(v) if !v.is_empty() => Ok(Secret {
            name: name.into(),
            value: v.clone(),
        }),
        _ => Err(SecretLoadError(format!("missing required secret: {name}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_ok() {
        let env = HashMap::from([("API_KEY".into(), "abc123".into())]);
        let s = load_secret("API_KEY", &env).unwrap();
        assert_eq!(s.value(), "abc123");
        assert!(!format!("{:?}", s).contains("abc123"));
        assert_eq!(format!("{s}"), "***");
    }

    #[test]
    fn missing() {
        let err = load_secret("API_KEY", &HashMap::new()).unwrap_err();
        assert!(!err.0.contains("abc"));
    }
}
