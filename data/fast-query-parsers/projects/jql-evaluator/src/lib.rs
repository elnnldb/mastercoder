//! JQL-like parser + evaluator sketch.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Eq(String, String),
    In(String, Vec<String>),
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
            while self.i < b.len()
                && (b[self.i].is_ascii_alphanumeric() || b[self.i] == b'_' || b[self.i] == b'-')
            {
                self.i += 1;
            }
            return Ok(&self.s[start..self.i]);
        }
        match b[self.i] {
            b'=' | b'(' | b')' | b',' => {
                self.i += 1;
                Ok(&self.s[start..self.i])
            }
            _ => Err(Err_::Unexpected(format!("{}", b[self.i] as char))),
        }
    }

    fn peek_is(&mut self, want: &str) -> bool {
        let save = self.i;
        match self.tok() {
            Ok(t) if t.eq_ignore_ascii_case(want) => true,
            _ => {
                self.i = save;
                false
            }
        }
    }

    fn primary(&mut self) -> Result<Expr, Err_> {
        if self.peek_is("(") {
            let e = self.or_expr()?;
            match self.tok()? {
                ")" => Ok(e),
                t => Err(Err_::Unexpected(t.into())),
            }
        } else {
            let field = self.tok()?.to_string();
            if self.peek_is("=") {
                let value = self.tok()?.to_string();
                Ok(Expr::Eq(field, value))
            } else if self.peek_is("IN") {
                if self.tok()? != "(" {
                    return Err(Err_::Unexpected("expected (".into()));
                }
                let mut vals = Vec::new();
                loop {
                    vals.push(self.tok()?.to_string());
                    match self.tok()? {
                        "," => continue,
                        ")" => break,
                        t => return Err(Err_::Unexpected(t.into())),
                    }
                }
                Ok(Expr::In(field, vals))
            } else {
                Err(Err_::Unexpected("expected = or IN".into()))
            }
        }
    }

    fn and_expr(&mut self) -> Result<Expr, Err_> {
        let mut left = self.primary()?;
        while self.peek_is("AND") {
            let right = self.primary()?;
            left = Expr::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn or_expr(&mut self) -> Result<Expr, Err_> {
        let mut left = self.and_expr()?;
        while self.peek_is("OR") {
            let right = self.and_expr()?;
            left = Expr::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }
}

pub fn parse(input: &str) -> Result<Expr, Err_> {
    let mut p = P { s: input, i: 0 };
    let e = p.or_expr()?;
    match p.tok() {
        Err(Err_::Eof) => Ok(e),
        Ok(t) => Err(Err_::Unexpected(t.into())),
        Err(e) => Err(e),
    }
}

pub fn eval(expr: &Expr, fields: &HashMap<&str, &str>) -> bool {
    match expr {
        Expr::Eq(f, v) => fields.get(f.as_str()).copied() == Some(v.as_str()),
        Expr::In(f, vs) => fields
            .get(f.as_str())
            .copied()
            .map(|cur| vs.iter().any(|x| x == cur))
            .unwrap_or(false),
        Expr::And(a, b) => eval(a, fields) && eval(b, fields),
        Expr::Or(a, b) => eval(a, fields) || eval(b, fields),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_and_or() {
        let e = parse("project = DEMO AND status IN (Open, Done)").unwrap();
        let mut m = HashMap::new();
        m.insert("project", "DEMO");
        m.insert("status", "Open");
        assert!(eval(&e, &m));
        m.insert("status", "Blocked");
        assert!(!eval(&e, &m));
    }

    #[test]
    fn precedence() {
        // A OR B AND C  with A false, B true, C false => false
        // (false) OR (true AND false) => false
        let e = parse("project = X OR status = Open AND bog = 1").unwrap();
        let mut m = HashMap::new();
        m.insert("project", "Y");
        m.insert("status", "Open");
        m.insert("bog", "0");
        assert!(!eval(&e, &m));
    }
}
