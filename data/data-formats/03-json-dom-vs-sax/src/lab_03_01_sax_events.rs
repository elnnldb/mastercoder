//! Lab 03-01 — SAX-style event stream
//!
//! **WHY:** Event parsers scale; they never need the whole DOM.
//! **WORKED EXAMPLE:** `[1,true]` → StartArray, Number, Bool, EndArray.
//! **HARD MODE:** Rebuild event emitter.

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    StartObject,
    EndObject,
    StartArray,
    EndArray,
    Key(String),
    String(String),
    Number(String),
    Bool(bool),
    Null,
}

/// Minimal SAX emitter for arrays/objects of scalars (teaching subset).
pub fn events(input: &str) -> Result<Vec<Event>, String> {
    let mut out = Vec::new();
    let b = input.as_bytes();
    let mut i = 0usize;
    // stack: true = object, false = array
    let mut stack: Vec<bool> = Vec::new();
    let mut expect_key = false;
    while i < b.len() {
        match b[i] {
            b' ' | b'\n' | b'\t' | b'\r' => i += 1,
            b'{' => {
                out.push(Event::StartObject);
                stack.push(true);
                expect_key = true;
                i += 1;
            }
            b'}' => {
                out.push(Event::EndObject);
                stack.pop();
                expect_key = false;
                i += 1;
            }
            b'[' => {
                out.push(Event::StartArray);
                stack.push(false);
                expect_key = false;
                i += 1;
            }
            b']' => {
                out.push(Event::EndArray);
                stack.pop();
                expect_key = false;
                i += 1;
            }
            b':' => i += 1,
            b',' => {
                expect_key = stack.last().copied().unwrap_or(false);
                i += 1;
            }
            b'"' => {
                i += 1;
                let start = i;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                if i >= b.len() {
                    return Err("unterminated".into());
                }
                let s = std::str::from_utf8(&b[start..i])
                    .map_err(|e| e.to_string())?
                    .to_string();
                i += 1;
                if expect_key {
                    out.push(Event::Key(s));
                    expect_key = false;
                } else {
                    out.push(Event::String(s));
                }
            }
            b't' if input[i..].starts_with("true") => {
                out.push(Event::Bool(true));
                i += 4;
            }
            b'f' if input[i..].starts_with("false") => {
                out.push(Event::Bool(false));
                i += 5;
            }
            b'n' if input[i..].starts_with("null") => {
                out.push(Event::Null);
                i += 4;
            }
            c if c == b'-' || c.is_ascii_digit() => {
                let start = i;
                i += 1;
                while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                    i += 1;
                }
                out.push(Event::Number(input[start..i].to_string()));
            }
            other => return Err(format!("bad {other}")),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_events() {
        assert_eq!(
            events("[1,true]").unwrap(),
            vec![
                Event::StartArray,
                Event::Number("1".into()),
                Event::Bool(true),
                Event::EndArray,
            ]
        );
    }

    #[test]
    fn object_key() {
        let e = events(r#"{"a":1}"#).unwrap();
        assert_eq!(e[0], Event::StartObject);
        assert_eq!(e[1], Event::Key("a".into()));
        assert_eq!(e[2], Event::Number("1".into()));
    }
}
