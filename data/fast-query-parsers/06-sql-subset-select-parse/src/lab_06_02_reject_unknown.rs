//! Lab 06-02 — Reject unknown
//!
//! **WHY:** Subset parsers must fail closed on unknown keywords.
//! **WORKED EXAMPLE:** JOIN / ORDER BY / trailing junk => Err.
//! **HARD MODE:** Wipe; rebuild parse_select_strict.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Select {
    pub columns: Vec<String>,
    pub from: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlErr {
    Unexpected(String),
    Eof,
}

fn tok<'a>(input: &'a str, i: &mut usize) -> Result<&'a str, SqlErr> {
    let b = input.as_bytes();
    while *i < b.len() && b[*i].is_ascii_whitespace() {
        *i += 1;
    }
    if *i >= b.len() {
        return Err(SqlErr::Eof);
    }
    let start = *i;
    if b[*i].is_ascii_alphanumeric() || b[*i] == b'_' || b[*i] == b'*' {
        *i += 1;
        while *i < b.len() && (b[*i].is_ascii_alphanumeric() || b[*i] == b'_') {
            *i += 1;
        }
        return Ok(&input[start..*i]);
    }
    if b[*i] == b',' {
        *i += 1;
        return Ok(",");
    }
    Err(SqlErr::Unexpected(format!("byte {}", b[*i])))
}

pub fn parse_select_strict(input: &str) -> Result<Select, SqlErr> {
    let mut i = 0;
    let t = tok(input, &mut i)?;
    if !t.eq_ignore_ascii_case("SELECT") {
        return Err(SqlErr::Unexpected(t.into()));
    }
    let mut columns = Vec::new();
    loop {
        columns.push(tok(input, &mut i)?.to_string());
        match tok(input, &mut i)? {
            "," => continue,
            t if t.eq_ignore_ascii_case("FROM") => break,
            t => return Err(SqlErr::Unexpected(t.into())),
        }
    }
    let from = tok(input, &mut i)?.to_string();
    match tok(input, &mut i) {
        Err(SqlErr::Eof) => Ok(Select { columns, from }),
        Ok(t) => Err(SqlErr::Unexpected(t.into())),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_join() {
        let e = parse_select_strict("SELECT a FROM t JOIN u").unwrap_err();
        assert_eq!(e, SqlErr::Unexpected("JOIN".into()));
    }

    #[test]
    fn rejects_trailing() {
        assert!(matches!(
            parse_select_strict("SELECT a FROM t ORDER"),
            Err(SqlErr::Unexpected(_))
        ));
    }

    #[test]
    fn accepts_subset() {
        let s = parse_select_strict("SELECT a FROM t").unwrap();
        assert_eq!(s.from, "t");
    }
}
