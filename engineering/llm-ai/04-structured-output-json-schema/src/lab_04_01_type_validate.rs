//! Lab 04-01 — Validate model JSON types (schema sketch)
//!
//! **WHY:** Structured outputs must match a JSON Schema-like contract.
//! **WORKED EXAMPLE:** Tiny JsonValue + type check against Schema.
//! **HARD MODE:** Wipe; rebuild type_check.
//! Fixtures only — no model download.

#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Number(i64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaType {
    Null,
    Boolean,
    Number,
    String,
    Array,
    Object,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema {
    pub ty: SchemaType,
}

pub fn type_of(v: &JsonValue) -> SchemaType {
    match v {
        JsonValue::Null => SchemaType::Null,
        JsonValue::Bool(_) => SchemaType::Boolean,
        JsonValue::Number(_) => SchemaType::Number,
        JsonValue::String(_) => SchemaType::String,
        JsonValue::Array(_) => SchemaType::Array,
        JsonValue::Object(_) => SchemaType::Object,
    }
}

pub fn type_check(value: &JsonValue, schema: &Schema) -> bool {
    type_of(value) == schema.ty
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_ok() {
        let v = JsonValue::String("hi".into());
        assert!(type_check(&v, &Schema { ty: SchemaType::String }));
        assert!(!type_check(&v, &Schema { ty: SchemaType::Number }));
    }

    #[test]
    fn object_and_array() {
        assert!(type_check(
            &JsonValue::Array(vec![]),
            &Schema {
                ty: SchemaType::Array
            }
        ));
        assert!(type_check(
            &JsonValue::Object(vec![]),
            &Schema {
                ty: SchemaType::Object
            }
        ));
    }
}
