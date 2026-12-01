//! Lab 08-01 — Quoted CSV fields
//!
//! **WHY:** CSV quoting is a classic parser minefield.
//! **WORKED EXAMPLE:** `"a,b",c` → ["a,b","c"].
//! **HARD MODE:** Rebuild record parser.

pub fn parse_csv_line(line: &str) -> Result<Vec<String>, String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                if in_quotes {
                    if chars.peek() == Some(&'"') { chars.next(); cur.push('"'); }
                    else { in_quotes = false; }
                } else if cur.is_empty() { in_quotes = true; }
                else { cur.push('"'); }
            }
            ',' if !in_quotes => fields.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    if in_quotes { return Err("unterminated quote".into()); }
    fields.push(cur);
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quoted_comma() {
        assert_eq!(parse_csv_line(r#""a,b",c"#).unwrap(), vec!["a,b", "c"]);
    }
    #[test]
    fn escaped_quote() {
        assert_eq!(parse_csv_line(r#""a""b",x"#).unwrap(), vec!["a\"b", "x"]);
    }
}
