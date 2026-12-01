//! Lab 08-01 — project = X
//!
//! **WHY:** JQL-like field equality is the grammar atom.
//! **WORKED EXAMPLE:** Parse `project = DEMO`.
//! **HARD MODE:** Wipe; rebuild parse_eq.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EqExpr {
    pub field: String,
    pub value: String,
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
    if b[*i] == b'=' {
        *i += 1;
        return Ok("=");
    }
    Err(JqlErr::Unexpected(format!("{}", b[*i] as char)))
}

pub fn parse_eq(input: &str) -> Result<EqExpr, JqlErr> {
    let mut i = 0;
    let field = tok(input, &mut i)?.to_string();
    let op = tok(input, &mut i)?;
    if op != "=" {
        return Err(JqlErr::Unexpected(op.into()));
    }
    let value = tok(input, &mut i)?.to_string();
    match tok(input, &mut i) {
        Err(JqlErr::Eof) => Ok(EqExpr { field, value }),
        Ok(t) => Err(JqlErr::Unexpected(t.into())),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_eq() {
        assert_eq!(
            parse_eq("project = DEMO").unwrap(),
            EqExpr {
                field: "project".into(),
                value: "DEMO".into()
            }
        );
    }
}
