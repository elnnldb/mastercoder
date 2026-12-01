//! Lab 09-02 — Parens grouping
//!
//! **WHY:** Parentheses override AND/OR precedence.
//! **WORKED EXAMPLE:** (A OR B) AND C
//! **HARD MODE:** Wipe; rebuild parse with parens.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Atom(String),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Err_ {
    Unexpected(String),
    Eof,
}

struct P<'a> {
    s: &'a str,
    i: usize,
}

impl<'a> P<'a> {
    fn tok(&mut self) -> Result<&'a str, Err_> {
        let b = self.s.as_bytes();
        while self.i < b.len() && b[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
        if self.i >= b.len() {
            return Err(Err_::Eof);
        }
        let start = self.i;
        if b[self.i].is_ascii_alphanumeric() || b[self.i] == b'_' {
            self.i += 1;
            while self.i < b.len() && (b[self.i].is_ascii_alphanumeric() || b[self.i] == b'_') {
                self.i += 1;
            }
            return Ok(&self.s[start..self.i]);
        }
        if matches!(b[self.i], b'(' | b')') {
            self.i += 1;
            return Ok(&self.s[start..self.i]);
        }
        Err(Err_::Unexpected(format!("{}", b[self.i] as char)))
    }

    fn peek_kw(&mut self, kw: &str) -> bool {
        let save = self.i;
        match self.tok() {
            Ok(t) if t.eq_ignore_ascii_case(kw) => true,
            _ => {
                self.i = save;
                false
            }
        }
    }

    fn primary(&mut self) -> Result<Expr, Err_> {
        let save = self.i;
        match self.tok()? {
            "(" => {
                let e = self.or_chain()?;
                match self.tok()? {
                    ")" => Ok(e),
                    t => Err(Err_::Unexpected(t.into())),
                }
            }
            _ => {
                self.i = save;
                Ok(Expr::Atom(self.tok()?.to_string()))
            }
        }
    }

    fn and_chain(&mut self) -> Result<Expr, Err_> {
        let mut left = self.primary()?;
        while self.peek_kw("AND") {
            let right = self.primary()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn or_chain(&mut self) -> Result<Expr, Err_> {
        let mut left = self.and_chain()?;
        while self.peek_kw("OR") {
            let right = self.and_chain()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }
}

pub fn parse(input: &str) -> Result<Expr, Err_> {
    let mut p = P { s: input, i: 0 };
    let e = p.or_chain()?;
    match p.tok() {
        Err(Err_::Eof) => Ok(e),
        Ok(t) => Err(Err_::Unexpected(t.into())),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parens_override() {
        let e = parse("(A OR B) AND C").unwrap();
        assert_eq!(
            e,
            Expr::And(
                Box::new(Expr::Or(
                    Box::new(Expr::Atom("A".into())),
                    Box::new(Expr::Atom("B".into())),
                )),
                Box::new(Expr::Atom("C".into())),
            )
        );
    }
}
