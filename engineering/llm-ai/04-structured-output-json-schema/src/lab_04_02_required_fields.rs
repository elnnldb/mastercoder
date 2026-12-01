//! Lab 04-02 — Required fields gate
//!
//! **WHY:** JSON Schema `required` must fail closed on model output.
//! **WORKED EXAMPLE:** Object must contain all required keys.
//! **HARD MODE:** Wipe; rebuild required_ok.

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(i64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

pub fn object_has_key(obj: &[(String, JsonValue)], key: &str) -> bool {
    obj.iter().any(|(k, _)| k == key)
}

pub fn required_ok(value: &JsonValue, required: &[&str]) -> bool {
    match value {
        JsonValue::Object(fields) => required.iter().all(|k| object_has_key(fields, k)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_required_present() {
        let v = JsonValue::Object(vec![
            ("name".into(), JsonValue::String("a".into())),
            ("age".into(), JsonValue::Number(1)),
        ]);
        assert!(required_ok(&v, &["name", "age"]));
    }

    #[test]
    fn missing_required_fails() {
        let v = JsonValue::Object(vec![("name".into(), JsonValue::String("a".into()))]);
        assert!(!required_ok(&v, &["name", "age"]));
    }

    #[test]
    fn non_object_fails() {
        assert!(!required_ok(&JsonValue::String("x".into()), &["name"]));
    }
}
