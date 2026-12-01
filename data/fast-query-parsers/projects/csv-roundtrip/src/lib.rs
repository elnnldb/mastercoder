//! RFC 4180 CSV round-trip sketch.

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

pub fn encode_record(fields: &[String]) -> String {
    let body = fields
        .iter()
        .map(|f| {
            if f.contains(',') || f.contains('"') || f.contains('\n') || f.contains('\r') {
                format!("\"{}\"", f.replace('"', "\"\""))
            } else {
                f.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("{body}\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let fields = vec!["a".into(), "b,c".into(), "d\"e".into(), "x\ny".into()];
        let enc = encode_record(&fields);
        assert!(enc.ends_with("\r\n"));
        let parsed = parse_record(&enc).unwrap();
        assert_eq!(parsed, fields);
        assert_eq!(encode_record(&parsed), enc);
    }
}
