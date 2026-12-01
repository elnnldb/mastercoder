//! Lab 10-02 — Semantics preserved
//!
//! **WHY:** Normalization must not alter string literals / idents.
//! **WORKED EXAMPLE:** Collapse outside quotes only.
//! **HARD MODE:** Wipe; rebuild normalize_preserving_strings.

pub fn normalize_preserving_strings(input: &str) -> String {
    let mut out = String::new();
    let mut in_str = false;
    let mut escape = false;
    let mut last_space = true;
    for ch in input.chars() {
        if in_str {
            out.push(ch);
            if escape {
                escape = false;
            } else if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        if ch == '"' {
            if !last_space && !out.is_empty() && !out.ends_with(' ') {
                // keep adjacent as-is
            }
            out.push(ch);
            in_str = true;
            last_space = false;
            continue;
        }
        if ch.is_ascii_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(ch);
            last_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_string_spaces() {
        let s = r#"name =  "a  b"  AND x=1"#;
        assert_eq!(normalize_preserving_strings(s), r#"name = "a  b" AND x=1"#);
    }

    #[test]
    fn idents_untouched() {
        assert_eq!(normalize_preserving_strings("statusIN"), "statusIN");
    }
}
