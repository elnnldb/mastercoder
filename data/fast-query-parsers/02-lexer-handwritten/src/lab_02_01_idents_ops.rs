//! Lab 02-01 — Idents and ops
//!
//! **WHY:** Hand lexers own token boundaries for query dialects.
//! **WORKED EXAMPLE:** Lex ASCII idents and =, (, ), , operators.
//! **HARD MODE:** Wipe; rebuild next_token.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Op(String),
    Eof,
}

pub fn next_token(input: &str, i: &mut usize) -> Result<Tok, usize> {
    let b = input.as_bytes();
    while *i < b.len() && b[*i].is_ascii_whitespace() {
        *i += 1;
    }
    if *i >= b.len() {
        return Ok(Tok::Eof);
    }
    let start = *i;
    let c = b[*i];
    if c.is_ascii_alphabetic() || c == b'_' {
        *i += 1;
        while *i < b.len() && (b[*i].is_ascii_alphanumeric() || b[*i] == b'_') {
            *i += 1;
        }
        return Ok(Tok::Ident(input[start..*i].to_string()));
    }
    match c {
        b'=' | b'(' | b')' | b',' => {
            *i += 1;
            Ok(Tok::Op(input[start..*i].to_string()))
        }
        _ => Err(*i),
    }
}

pub fn lex_all(input: &str) -> Result<Vec<Tok>, usize> {
    let mut i = 0;
    let mut out = Vec::new();
    loop {
        match next_token(input, &mut i)? {
            Tok::Eof => break,
            t => out.push(t),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_project_eq() {
        let t = lex_all("project = DEMO").unwrap();
        assert_eq!(
            t,
            vec![
                Tok::Ident("project".into()),
                Tok::Op("=".into()),
                Tok::Ident("DEMO".into()),
            ]
        );
    }

    #[test]
    fn rejects_unknown_byte() {
        assert_eq!(lex_all("a @ b"), Err(2));
    }
}
