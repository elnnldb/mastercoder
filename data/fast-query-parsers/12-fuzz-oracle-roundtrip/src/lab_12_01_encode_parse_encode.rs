//! Lab 12-01 — Encode→parse→encode
//!
//! **WHY:** Round-trip equality is the oracle for lossless subsets.
//! **WORKED EXAMPLE:** Tiny CSV-like field list codec.
//! **HARD MODE:** Wipe; rebuild encode/parse.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row(pub Vec<String>);

pub fn encode(row: &Row) -> String {
    row.0
        .iter()
        .map(|f| {
            if f.contains(',') || f.contains('"') {
                format!("\"{}\"", f.replace('"', "\"\""))
            } else {
                f.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn parse(s: &str) -> Result<Row, &'static str> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut chars = s.chars().peekable();
    let mut in_q = false;
    while let Some(c) = chars.next() {
        if in_q {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_q = false;
                }
            } else {
                cur.push(c);
            }
        } else {
            match c {
                '"' => in_q = true,
                ',' => {
                    fields.push(std::mem::take(&mut cur));
                }
                other => cur.push(other),
            }
        }
    }
    if in_q {
        return Err("unterminated");
    }
    fields.push(cur);
    Ok(Row(fields))
}

pub fn encode_parse_encode(row: &Row) -> Result<String, &'static str> {
    let e1 = encode(row);
    let p = parse(&e1)?;
    Ok(encode(&p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_equality() {
        let row = Row(vec!["a".into(), "b,c".into(), "d\"e".into()]);
        let e1 = encode(&row);
        let e2 = encode_parse_encode(&row).unwrap();
        assert_eq!(e1, e2);
        assert_eq!(parse(&e1).unwrap(), row);
    }
}
