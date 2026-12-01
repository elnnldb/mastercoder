//! SQL subset parser — SELECT … FROM … [WHERE a = b].

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Select {
    pub columns: Vec<String>,
    pub from: String,
    pub where_eq: Option<(String, String)>,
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
    if matches!(b[*i], b'=' | b',') {
        *i += 1;
        return Ok(&input[start..*i]);
    }
    Err(SqlErr::Unexpected(format!("byte {}", b[*i])))
}

pub fn parse_select(input: &str) -> Result<Select, SqlErr> {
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
        Err(SqlErr::Eof) => Ok(Select {
            columns,
            from,
            where_eq: None,
        }),
        Ok(t) if t.eq_ignore_ascii_case("WHERE") => {
            let left = tok(input, &mut i)?.to_string();
            if tok(input, &mut i)? != "=" {
                return Err(SqlErr::Unexpected("expected =".into()));
            }
            let right = tok(input, &mut i)?.to_string();
            match tok(input, &mut i) {
                Err(SqlErr::Eof) => Ok(Select {
                    columns,
                    from,
                    where_eq: Some((left, right)),
                }),
                Ok(t) => Err(SqlErr::Unexpected(t.into())),
                Err(e) => Err(e),
            }
        }
        Ok(t) => Err(SqlErr::Unexpected(t.into())),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_where() {
        let s = parse_select("SELECT a, b FROM t WHERE x = 1").unwrap();
        assert_eq!(s.columns, vec!["a", "b"]);
        assert_eq!(s.where_eq, Some(("x".into(), "1".into())));
    }

    #[test]
    fn rejects_join() {
        assert!(matches!(
            parse_select("SELECT a FROM t JOIN u"),
            Err(SqlErr::Unexpected(_))
        ));
    }
}
