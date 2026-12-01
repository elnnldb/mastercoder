//! Lab 13-01 — redact secrets from logs
//!
//! **WHY:** API keys and tokens in logs are a top incident class.
//!
//! **WORKED EXAMPLE:** redact patterns in structured JSON-like maps.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use std::collections::BTreeMap;

const SENSITIVE: &[&str] = &["password", "token", "api_key", "secret", "authorization"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Jsonish {
    Null,
    Str(String),
    Map(BTreeMap<String, Jsonish>),
    Arr(Vec<Jsonish>),
}

pub fn redact(obj: &Jsonish) -> Jsonish {
    match obj {
        Jsonish::Map(m) => {
            let mut out = BTreeMap::new();
            for (k, v) in m {
                if SENSITIVE.contains(&k.to_ascii_lowercase().as_str()) {
                    out.insert(k.clone(), Jsonish::Str("***".into()));
                } else {
                    out.insert(k.clone(), redact(v));
                }
            }
            Jsonish::Map(out)
        }
        Jsonish::Arr(a) => Jsonish::Arr(a.iter().map(redact).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_nested_token() {
        let mut inner = BTreeMap::new();
        inner.insert("token".into(), Jsonish::Str("sekrit".into()));
        let mut root = BTreeMap::new();
        root.insert("user".into(), Jsonish::Map(inner));
        root.insert("ok".into(), Jsonish::Str("yes".into()));
        let out = redact(&Jsonish::Map(root));
        match out {
            Jsonish::Map(m) => {
                assert_eq!(m.get("ok"), Some(&Jsonish::Str("yes".into())));
                match m.get("user") {
                    Some(Jsonish::Map(u)) => {
                        assert_eq!(u.get("token"), Some(&Jsonish::Str("***".into())));
                    }
                    _ => panic!("expected nested map"),
                }
            }
            _ => panic!("expected map"),
        }
    }
}
