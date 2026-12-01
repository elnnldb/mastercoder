//! Lab 13-01 — Extract field-set from emitter output (oracle input)
//!
//! **WHY:** Oracles compare semantic field sets, not pretty-printed whitespace.
//! **WORKED EXAMPLE:** parse `pub age: i64` / `long age` lines into sorted names.
//! **HARD MODE:** Rebuild extractors for rust + java sketches.

pub fn rust_field_names(emitted: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in emitted.lines() {
        let t = line.trim();
        // pub name: Type
        if let Some(rest) = t.strip_prefix("pub ") {
            if let Some((name, _)) = rest.split_once(':') {
                let n = name.trim();
                if n != "struct" && !n.is_empty() {
                    names.push(n.to_string());
                }
            }
        }
    }
    names.sort();
    names
}

pub fn java_field_names(emitted: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in emitted.lines() {
        let t = line.trim().trim_end_matches(';');
        if t.starts_with("public ") && !t.starts_with("public class") && !t.starts_with("public record") {
            let parts: Vec<_> = t.split_whitespace().collect();
            // public Type name
            if parts.len() >= 3 {
                names.push(parts[2].to_string());
            }
        }
    }
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_rust() {
        let code = "pub struct P {\n    pub age: i64,\n    pub nick: Option<Vec<u8>>,\n}\n";
        assert_eq!(rust_field_names(code), vec!["age", "nick"]);
    }

    #[test]
    fn extract_java() {
        let code = "public class P {\n    public long age;\n    public byte[] nick;\n}\n";
        assert_eq!(java_field_names(code), vec!["age", "nick"]);
    }
}
