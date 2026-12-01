//! Lab 17-01 — Schema evolution compatibility
//!
//! **WHY:** Additive optional fields are forward-safe; removing required fields breaks readers.
//! **WORKED EXAMPLE:** v1→v2 add optional ok; remove required not compatible.
//! **HARD MODE:** Wipe; model avro-style rules; teach consumer-first deploy.

use std::collections::HashSet;

#[derive(Clone)]
pub struct Field {
    pub name: String,
    pub required: bool,
}

impl Field {
    pub fn new(name: &str, required: bool) -> Self {
        Self { name: name.to_string(), required }
    }
}

pub struct Schema {
    pub fields: Vec<Field>,
}

impl Schema {
    pub fn new(fields: Vec<Field>) -> Self { Self { fields } }
    pub fn names(&self) -> HashSet<String> {
        self.fields.iter().map(|f| f.name.clone()).collect()
    }
    pub fn required_names(&self) -> HashSet<String> {
        self.fields.iter().filter(|f| f.required).map(|f| f.name.clone()).collect()
    }
}

pub fn compatible(reader: &Schema, writer: &Schema) -> bool {
    reader.required_names().is_subset(&writer.names())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schema() {
        let v1 = Schema::new(vec![Field::new("id", true), Field::new("name", true)]);
        let v2 = Schema::new(vec![Field::new("id", true), Field::new("name", true), Field::new("email", false)]);
        let v_bad = Schema::new(vec![Field::new("id", true)]);
        assert!(compatible(&v1, &v2));
        assert!(!compatible(&v1, &v_bad));
    }
}

