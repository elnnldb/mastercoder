//! Lab 05-02 — CRLF round-trip fields
//!
//! **WHY:** Lossless CSV claims require encode(parse(x)) == x for subset.
//! **WORKED EXAMPLE:** Fields round-trip with CRLF record separator.
//! **HARD MODE:** Wipe; rebuild encode_record + roundtrip.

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
                ',' => fields.push(std::mem::take(&mut cur)),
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

pub fn encode_field(f: &str) -> String {
    if f.contains(',') || f.contains('"') || f.contains('\n') || f.contains('\r') {
        format!("\"{}\"", f.replace('"', "\"\""))
    } else {
        f.to_string()
    }
}

pub fn encode_record(fields: &[String]) -> String {
    let body = fields.iter().map(|f| encode_field(f)).collect::<Vec<_>>().join(",");
    format!("{body}\r\n")
}

pub fn roundtrip(fields: &[String]) -> Result<Vec<String>, CsvErr> {
    let enc = encode_record(fields);
    parse_record(&enc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crlf_roundtrip() {
        let fields = vec!["a".into(), "b,c".into(), "d\"e".into()];
        let enc = encode_record(&fields);
        assert!(enc.ends_with("\r\n"));
        assert_eq!(roundtrip(&fields).unwrap(), fields);
    }

    #[test]
    fn plain_fields() {
        let fields = vec!["x".into(), "y".into()];
        assert_eq!(encode_record(&fields), "x,y\r\n");
    }
}
