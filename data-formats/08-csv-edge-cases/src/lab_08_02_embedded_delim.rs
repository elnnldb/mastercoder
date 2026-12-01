//! Lab 08-02 — Embedded delimiter / newline
//!
//! **WHY:** Quoted fields may contain newlines; record boundaries shift.
//! **WORKED EXAMPLE:** `"a\nb",c` is one record.
//! **HARD MODE:** Rebuild multi-line record reader.

use crate::lab_08_01_quoted_fields::parse_csv_line;

pub fn parse_csv_record(input: &str) -> Result<(Vec<String>, usize), String> {
    let chars: Vec<char> = input.chars().collect();
    let mut in_quotes = false;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            if in_quotes && i + 1 < chars.len() && chars[i + 1] == '"' { i += 2; continue; }
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if (c == '\n' || c == '\r') && !in_quotes { break; }
        i += 1;
    }
    let line: String = chars[..i].iter().collect();
    let fields = parse_csv_line(&line)?;
    let mut used = i;
    if used < chars.len() && chars[used] == '\r' { used += 1; }
    if used < chars.len() && chars[used] == '\n' { used += 1; }
    Ok((fields, used))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_newline() {
        let (fields, used) = parse_csv_record("\"a\nb\",c\nnext").unwrap();
        assert_eq!(fields, vec!["a\nb", "c"]);
        assert!(used > 0);
        assert!(input_rest_ok(used));
    }
    fn input_rest_ok(used: usize) -> bool {
        let s = "\"a\nb\",c\nnext";
        s[used..].starts_with("next")
    }
}
