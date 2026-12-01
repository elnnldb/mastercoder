//! Lab 07-01 — Identifier mangling / hygiene
//!
//! **WHY:** ASN.1 names can collide with Rust/Java keywords (`type`, `class`, hyphens).
//! **WORKED EXAMPLE:** `type` → `r#type` (Rust); `class` → `class_` (Java).
//! **HARD MODE:** Rebuild keyword sets; hyphen → underscore.

pub fn mangle_rust(ident: &str) -> String {
    let base = ident.replace('-', "_");
    const KW: &[&str] = &[
        "type", "fn", "mod", "pub", "struct", "enum", "impl", "match", "use", "crate", "self",
        "super",
    ];
    if KW.contains(&base.as_str()) {
        format!("r#{base}")
    } else {
        base
    }
}

pub fn mangle_java(ident: &str) -> String {
    let base = ident.replace('-', "_");
    const KW: &[&str] = &[
        "class", "interface", "package", "public", "private", "protected", "static", "final",
        "void", "int", "long", "boolean", "new", "return", "if", "else", "for", "while",
    ];
    if KW.contains(&base.as_str()) {
        format!("{base}_")
    } else {
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_keywords_and_hyphen() {
        assert_eq!(mangle_rust("type"), "r#type");
        assert_eq!(mangle_rust("msg-id"), "msg_id");
        assert_eq!(mangle_rust("age"), "age");
    }

    #[test]
    fn java_keywords() {
        assert_eq!(mangle_java("class"), "class_");
        assert_eq!(mangle_java("msg-id"), "msg_id");
        assert_eq!(mangle_java("age"), "age");
    }
}
