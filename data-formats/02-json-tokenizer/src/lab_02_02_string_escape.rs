//! Lab 02-02 — JSON string escape decode
//!
//! **WHY:** Escapes are where many parsers go wrong.
//! **WORKED EXAMPLE:** `\"` `\\` `\n` decoded.
//! **HARD MODE:** Rebuild unescape; reject unknown escapes.

pub fn unescape_json_string(raw: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' { out.push(c); continue; }
        match chars.next() {
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('/') => out.push('/'),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(other) => return Err(format!("bad escape \\{other}")),
            None => return Err("trailing backslash".into()),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escapes() {
        assert_eq!(unescape_json_string(r#"a\"b\\c"#).unwrap(), "a\"b\\c");
        assert_eq!(unescape_json_string(r#"x\ny"#).unwrap(), "x\ny");
    }
    #[test]
    fn reject() { assert!(unescape_json_string(r#"\q"#).is_err()); }
}
