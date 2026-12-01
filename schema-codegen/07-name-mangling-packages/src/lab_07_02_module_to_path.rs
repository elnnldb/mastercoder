//! Lab 07-02 — ASN.1 module → crate / package path
//!
//! **WHY:** `Foo-Bar` module must become a valid Rust crate path / Java package segment.
//! **WORKED EXAMPLE:** `PKIX1Explicit-2009` → rust `pkix1explicit_2009`, java `pkix1explicit_2009`.
//! **HARD MODE:** Rebuild normalization; reject empty segments.

pub fn module_to_rust_crate(module: &str) -> String {
    normalize(module)
}

pub fn module_to_java_package(module: &str, root: &str) -> String {
    let seg = normalize(module);
    if root.is_empty() {
        seg
    } else {
        format!("{root}.{seg}")
    }
}

fn normalize(module: &str) -> String {
    let mut s = String::new();
    for c in module.chars() {
        if c.is_ascii_alphanumeric() {
            s.extend(c.to_lowercase());
        } else if c == '-' || c == '_' || c == '.' {
            if !s.ends_with('_') {
                s.push('_');
            }
        }
        // skip other punctuation
    }
    s.trim_matches('_').to_string()
}

pub fn rust_mod_path(module: &str, type_name: &str) -> String {
    format!("{}::{}", module_to_rust_crate(module), type_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(module_to_rust_crate("PKIX1Explicit-2009"), "pkix1explicit_2009");
        assert_eq!(
            module_to_java_package("PKIX1Explicit-2009", "com.example"),
            "com.example.pkix1explicit_2009"
        );
        assert_eq!(
            rust_mod_path("My-Mod", "Person"),
            "my_mod::Person"
        );
    }
}
