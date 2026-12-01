//! Lab 05-01 — Quoted commas
//!
//! **WHY:** RFC 4180 fields may contain commas when quoted.
//! **WORKED EXAMPLE:** Parse a,"b,c",d into three fields.
//! **HARD MODE:** Wipe; rebuild parse_record.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvErr {
    UnterminatedQuote,
}

pub fn parse_record(line: &str) -> Result<Vec<String>, CsvErr> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut chars = line.chars().peekable();
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => {
                    fields.push(std::mem::take(&mut cur));
                }
                '\r' => {}
                '\n' => break,
                other => cur.push(other),
            }
        }
    }
    if in_quotes {
        return Err(CsvErr::UnterminatedQuote);
    }
    fields.push(cur);
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_comma() {
        assert_eq!(
            parse_record(r#"a,"b,c",d"#).unwrap(),
            vec!["a".to_string(), "b,c".to_string(), "d".to_string()]
        );
    }

    #[test]
    fn doubled_quote() {
        assert_eq!(
            parse_record(r#""d""e""#).unwrap(),
            vec!["d\"e".to_string()]
        );
    }
}
