//! Lab 13-01 — Log line redaction
//!
//! **WHY:** Structured logs still need field-level redaction.
//! **WORKED EXAMPLE:** {"password": "***", "user": "a"}.
//! **HARD MODE:** Rebuild recursive redactor.
//! DEFENSIVE ONLY.

use std::collections::{BTreeMap, HashSet};

fn sensitive_keys() -> HashSet<&'static str> {
    HashSet::from(["password", "token", "secret", "ssn", "authorization"])
}

#[derive(Debug, Clone, PartialEq)]
pub enum JsonVal {
    Str(String),
    Int(i64),
    Obj(BTreeMap<String, JsonVal>),
    Arr(Vec<JsonVal>),
}

pub fn redact_obj(obj: &JsonVal) -> JsonVal {
    match obj {
        JsonVal::Obj(map) => {
            let mut out = BTreeMap::new();
            for (k, v) in map {
                if sensitive_keys().contains(k.to_ascii_lowercase().as_str()) {
                    out.insert(k.clone(), JsonVal::Str("***".into()));
                } else {
                    out.insert(k.clone(), redact_obj(v));
                }
            }
            JsonVal::Obj(out)
        }
        JsonVal::Arr(xs) => JsonVal::Arr(xs.iter().map(redact_obj).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested() {
        let raw = JsonVal::Obj(BTreeMap::from([
            ("user".into(), JsonVal::Str("a".into())),
            ("password".into(), JsonVal::Str("x".into())),
            (
                "meta".into(),
                JsonVal::Obj(BTreeMap::from([
                    ("token".into(), JsonVal::Str("t".into())),
                    ("ok".into(), JsonVal::Int(1)),
                ])),
            ),
        ]));
        let out = redact_obj(&raw);
        if let JsonVal::Obj(m) = out {
            assert_eq!(m["password"], JsonVal::Str("***".into()));
            if let JsonVal::Obj(meta) = &m["meta"] {
                assert_eq!(meta["token"], JsonVal::Str("***".into()));
                assert_eq!(meta["ok"], JsonVal::Int(1));
            } else {
                panic!("meta");
            }
            assert_eq!(m["user"], JsonVal::Str("a".into()));
        } else {
            panic!("obj");
        }
    }
}
