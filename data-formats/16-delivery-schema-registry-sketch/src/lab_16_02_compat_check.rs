//! Lab 16-02 — Compat check on register
//!
//! **WHY:** Registries should reject breaking changes for a subject.
//! **WORKED EXAMPLE:** removing a required field → incompatible.
//! **HARD MODE:** Rebuild compatibility checker.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field { pub name: String, pub required: bool }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaDef { pub fields: Vec<Field> }

#[derive(Debug, PartialEq, Eq)]
pub enum Compat { Compatible, Breaking(&'static str) }

pub fn check_compat(old: &SchemaDef, new: &SchemaDef) -> Compat {
    for f in &old.fields {
        if f.required && !new.fields.iter().any(|n| n.name == f.name) {
            return Compat::Breaking("removed required field");
        }
    }
    Compat::Compatible
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breaking_and_ok() {
        let old = SchemaDef { fields: vec![Field { name: "id".into(), required: true }] };
        let bad = SchemaDef { fields: vec![] };
        assert!(matches!(check_compat(&old, &bad), Compat::Breaking(_)));
        let good = SchemaDef { fields: vec![
            Field { name: "id".into(), required: true },
            Field { name: "nick".into(), required: false },
        ]};
        assert_eq!(check_compat(&old, &good), Compat::Compatible);
    }
}
