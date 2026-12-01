//! Lab 08-01 — Contract schema
//!
//! **WHY:** Consumer-driven contracts catch breaking producers before deploy.
//! **WORKED EXAMPLE:** validate payload against required/types schema.
//! **HARD MODE:** blank and rebuild.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType { Str, Int }

#[derive(Debug, Clone)]
pub enum Value {
    Str(String),
    Int(i64),
}

pub fn validate(payload: &HashMap<&str, Value>, schema: &HashMap<&str, FieldType>) -> Vec<String> {
    let mut errors = Vec::new();
    for (key, typ) in schema {
        match payload.get(key) {
            None => errors.push(format!("missing:{key}")),
            Some(Value::Str(_)) if *typ != FieldType::Str => errors.push(format!("type:{key}")),
            Some(Value::Int(_)) if *typ != FieldType::Int => errors.push(format!("type:{key}")),
            _ => {}
        }
    }
    errors
}

pub fn contract_ok(payload: &HashMap<&str, Value>, schema: &HashMap<&str, FieldType>) -> bool {
    validate(payload, schema).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema() -> HashMap<&'static str, FieldType> {
        HashMap::from([("id", FieldType::Str), ("qty", FieldType::Int)])
    }

    #[test]
    fn ok() {
        let payload = HashMap::from([
            ("id", Value::Str("a".into())),
            ("qty", Value::Int(1)),
        ]);
        assert!(contract_ok(&payload, &schema()));
    }

    #[test]
    fn errors() {
        let payload = HashMap::from([("id", Value::Int(1))]);
        let errs = validate(&payload, &schema());
        assert!(errs.iter().any(|e| e == "type:id"));
        assert!(errs.iter().any(|e| e == "missing:qty"));
    }
}
