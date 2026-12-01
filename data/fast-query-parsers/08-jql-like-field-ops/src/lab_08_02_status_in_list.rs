//! Lab 08-02 — status IN (...)
//!
//! **WHY:** IN-lists are core JQL-like filters.
//! **WORKED EXAMPLE:** status IN (Open, Done)
//! **HARD MODE:** Wipe; rebuild parse_in.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InExpr {
    pub field: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JqlErr {
    Unexpected(String),
    Eof,
}

fn tok<'a>(s: &'a str, i: &mut usize) -> Result<&'a str, JqlErr> {
    let b = s.as_bytes();
    while *i < b.len() && b[*i].is_ascii_whitespace() {
        *i += 1;
    }
    if *i >= b.len() {
        return Err(JqlErr::Eof);
    }
    let start = *i;
    if b[*i].is_ascii_alphanumeric() || b[*i] == b'_' {
        *i += 1;
        while *i < b.len() && (b[*i].is_ascii_alphanumeric() || b[*i] == b'_' || b[*i] == b'-') {
            *i += 1;
        }
        return Ok(&s[start..*i]);
    }
    match b[*i] {
        b'(' | b')' | b',' => {
            *i += 1;
            Ok(&s[start..*i])
        }
        _ => Err(JqlErr::Unexpected(format!("{}", b[*i] as char))),
    }
}

pub fn parse_in(input: &str) -> Result<InExpr, JqlErr> {
    let mut i = 0;
    let field = tok(input, &mut i)?.to_string();
    let kw = tok(input, &mut i)?;
    if !kw.eq_ignore_ascii_case("IN") {
        return Err(JqlErr::Unexpected(kw.into()));
    }
    if tok(input, &mut i)? != "(" {
        return Err(JqlErr::Unexpected("expected (".into()));
    }
    let mut values = Vec::new();
    loop {
        values.push(tok(input, &mut i)?.to_string());
        match tok(input, &mut i)? {
            "," => continue,
            ")" => break,
            t => return Err(JqlErr::Unexpected(t.into())),
        }
    }
    match tok(input, &mut i) {
        Err(JqlErr::Eof) => Ok(InExpr { field, values }),
        Ok(t) => Err(JqlErr::Unexpected(t.into())),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_in() {
        let e = parse_in("status IN (Open, Done)").unwrap();
        assert_eq!(e.field, "status");
        assert_eq!(e.values, vec!["Open".to_string(), "Done".to_string()]);
    }
}
