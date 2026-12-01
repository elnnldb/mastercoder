//! Lab 06-01 — SELECT WHERE AST
//!
//! **WHY:** Own a minimal SQL subset AST before binding/planning.
//! **WORKED EXAMPLE:** SELECT a, b FROM t WHERE x = 1
//! **HARD MODE:** Wipe; rebuild parse_select.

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
        let c = tok(input, &mut i)?;
        columns.push(c.to_string());
        let save = i;
        match tok(input, &mut i) {
            Ok(",") => continue,
            Ok(t) if t.eq_ignore_ascii_case("FROM") => break,
            Ok(t) => return Err(SqlErr::Unexpected(t.into())),
            Err(SqlErr::Eof) => {
                i = save;
                break;
            }
            Err(e) => return Err(e),
        }
    }
    let from = tok(input, &mut i)?.to_string();
    let save = i;
    match tok(input, &mut i) {
        Ok(t) if t.eq_ignore_ascii_case("WHERE") => {
            let left = tok(input, &mut i)?.to_string();
            let eq = tok(input, &mut i)?;
            if eq != "=" {
                return Err(SqlErr::Unexpected(eq.into()));
            }
            let right = tok(input, &mut i)?.to_string();
            // must be EOF
            let end = i;
            match tok(input, &mut i) {
                Err(SqlErr::Eof) => {}
                Ok(t) => return Err(SqlErr::Unexpected(t.into())),
                Err(e) => return Err(e),
            }
            let _ = end;
            Ok(Select {
                columns,
                from,
                where_eq: Some((left, right)),
            })
        }
        Err(SqlErr::Eof) => Ok(Select {
            columns,
            from,
            where_eq: None,
        }),
        Ok(t) => {
            let _ = save;
            Err(SqlErr::Unexpected(t.into()))
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_where() {
        let s = parse_select("SELECT a, b FROM t WHERE x = 1").unwrap();
        assert_eq!(
            s,
            Select {
                columns: vec!["a".into(), "b".into()],
                from: "t".into(),
                where_eq: Some(("x".into(), "1".into())),
            }
        );
    }

    #[test]
    fn parse_no_where() {
        let s = parse_select("SELECT * FROM t").unwrap();
        assert_eq!(s.columns, vec!["*".to_string()]);
        assert!(s.where_eq.is_none());
    }
}
