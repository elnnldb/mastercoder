//! Lab 02-02 — String escapes exact
//!
//! **WHY:** Escapes must round-trip; inventing unescape rules loses fidelity.
//! **WORKED EXAMPLE:** Lex "a\\"b" keeping decoded content exact for subset.
//! **HARD MODE:** Wipe; rebuild lex_string.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StrErr {
    Unterminated { at: usize },
    BadEscape { at: usize },
}

/// Subset: \" \\ \/ \n \t only (ASCII).
pub fn lex_string(input: &str, start: usize) -> Result<(String, usize), StrErr> {
    let b = input.as_bytes();
    if start >= b.len() || b[start] != b'"' {
        return Err(StrErr::Unterminated { at: start });
    }
    let mut i = start + 1;
    let mut out = String::new();
    while i < b.len() {
        match b[i] {
            b'"' => return Ok((out, i + 1)),
            b'\\' => {
                i += 1;
                if i >= b.len() {
                    return Err(StrErr::BadEscape { at: i - 1 });
                }
                match b[i] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    _ => return Err(StrErr::BadEscape { at: i }),
                }
                i += 1;
            }
            c => {
                out.push(c as char);
                i += 1;
            }
        }
    }
    Err(StrErr::Unterminated { at: start })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_exact() {
        let (s, end) = lex_string(r#""a\"b\n""#, 0).unwrap();
        assert_eq!(s, "a\"b\n");
        assert_eq!(end, 8);
    }

    #[test]
    fn bad_escape() {
        assert_eq!(lex_string(r#""\x""#, 0), Err(StrErr::BadEscape { at: 2 }));
    }

    #[test]
    fn unterminated() {
        assert_eq!(lex_string(r#""abc"#, 0), Err(StrErr::Unterminated { at: 0 }));
    }
}
