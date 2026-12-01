//! Lab 08-01 — OPTIONAL → Option / Optional
//!
//! **WHY:** Schema OPTIONAL must become a presence-aware host type.
//! **WORKED EXAMPLE:** optional INTEGER → Rust `Option<i64>`, Java `OptionalLong` note.
//! **HARD MODE:** Rebuild mapping for both targets.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Rust,
    Java,
}

pub fn map_optional(base_ty: &str, target: Target) -> String {
    match target {
        Target::Rust => format!("Option<{base_ty}>"),
        Target::Java => {
            // teaching: prefer Optional* for primitives, Optional<T> for refs
            match base_ty {
                "long" | "Long" => "OptionalLong".into(),
                "boolean" | "Boolean" => "Optional<Boolean>".into(),
                "byte[]" => "Optional<byte[]>".into(),
                other => format!("Optional<{other}>"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_option() {
        assert_eq!(map_optional("i64", Target::Rust), "Option<i64>");
        assert_eq!(map_optional("Vec<u8>", Target::Rust), "Option<Vec<u8>>");
    }

    #[test]
    fn java_optional() {
        assert_eq!(map_optional("long", Target::Java), "OptionalLong");
        assert_eq!(map_optional("Person", Target::Java), "Optional<Person>");
    }
}
