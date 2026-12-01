//! Lab 02-01 — Scan JSON tokens
//!
//! **WHY:** Tokenizers turn bytes into structural events before DOM/SAX.
//! **WORKED EXAMPLE:** `{"a":1}` → BeginObject, String, Colon, Number, EndObject.
//! **HARD MODE:** Rebuild scanner for this subset.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    BeginObject, EndObject, BeginArray, EndArray, Colon, Comma,
    String(String), Number(String), Null, True, False,
}

pub fn tokenize(input: &str) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let b = input.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        match b[i] {
            b' ' | b'\n' | b'\r' | b'\t' => i += 1,
            b'{' => { out.push(Tok::BeginObject); i += 1; }
            b'}' => { out.push(Tok::EndObject); i += 1; }
            b'[' => { out.push(Tok::BeginArray); i += 1; }
            b']' => { out.push(Tok::EndArray); i += 1; }
            b':' => { out.push(Tok::Colon); i += 1; }
            b',' => { out.push(Tok::Comma); i += 1; }
            b'"' => {
                i += 1;
                let start = i;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' { i = i.saturating_add(2); } else { i += 1; }
                }
                if i >= b.len() { return Err("unterminated string".into()); }
                let s = std::str::from_utf8(&b[start..i]).map_err(|e| e.to_string())?.to_string();
                out.push(Tok::String(s));
                i += 1;
            }
            b'n' if input[i..].starts_with("null") => { out.push(Tok::Null); i += 4; }
            b't' if input[i..].starts_with("true") => { out.push(Tok::True); i += 4; }
            b'f' if input[i..].starts_with("false") => { out.push(Tok::False); i += 5; }
            c if c == b'-' || c.is_ascii_digit() => {
                let start = i; i += 1;
                while i < b.len() && (b[i].is_ascii_digit() || matches!(b[i], b'.' | b'e' | b'E' | b'+' | b'-')) { i += 1; }
                out.push(Tok::Number(input[start..i].to_string()));
            }
            other => return Err(format!("unexpected byte {other}")),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn object_tokens() {
        let t = tokenize(r#"{"a":1}"#).unwrap();
        assert_eq!(t, vec![
            Tok::BeginObject, Tok::String("a".into()), Tok::Colon,
            Tok::Number("1".into()), Tok::EndObject,
        ]);
    }
}
