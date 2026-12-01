//! Lab 01-02 — Parse SEQUENCE into a teaching AST
//!
//! **WHY:** AST captures structure before type-mapping / encoding IR.
//! **WORKED EXAMPLE:** `Msg ::= SEQUENCE { id INTEGER }` → TypeAssign with one field.
//! **HARD MODE:** Rebuild recursive-descent for SEQUENCE fields only.

use crate::lab_01_01_tokenize_schema::{tokenize, Tok};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AstType {
    Integer,
    Boolean,
    OctetString,
    Sequence(Vec<AstField>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstField {
    pub name: String,
    pub ty: AstType,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeAssign {
    pub name: String,
    pub ty: AstType,
}

struct Parser {
    toks: Vec<Tok>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i)
    }
    fn bump(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.i).cloned();
        if t.is_some() {
            self.i += 1;
        }
        t
    }
    fn eat_kw(&mut self, kw: &str) -> Result<(), String> {
        match self.bump() {
            Some(Tok::Keyword(s)) if s == kw => Ok(()),
            other => Err(format!("expected keyword {kw}, got {other:?}")),
        }
    }
    fn parse_type(&mut self) -> Result<AstType, String> {
        match self.bump() {
            Some(Tok::Keyword(s)) if s == "INTEGER" => Ok(AstType::Integer),
            Some(Tok::Keyword(s)) if s == "BOOLEAN" => Ok(AstType::Boolean),
            Some(Tok::Keyword(s)) if s == "OCTET" => {
                self.eat_kw("STRING")?;
                Ok(AstType::OctetString)
            }
            Some(Tok::Keyword(s)) if s == "SEQUENCE" => {
                match self.bump() {
                    Some(Tok::LBrace) => {}
                    other => return Err(format!("expected '{{', got {other:?}")),
                }
                let mut fields = Vec::new();
                loop {
                    match self.peek() {
                        Some(Tok::RBrace) => {
                            self.bump();
                            break;
                        }
                        Some(Tok::Ident(_)) => {
                            let name = match self.bump() {
                                Some(Tok::Ident(n)) => n,
                                _ => unreachable!(),
                            };
                            let ty = self.parse_type()?;
                            let optional = matches!(self.peek(), Some(Tok::Optional));
                            if optional {
                                self.bump();
                            }
                            fields.push(AstField { name, ty, optional });
                            if matches!(self.peek(), Some(Tok::Comma)) {
                                self.bump();
                            }
                        }
                        other => return Err(format!("bad field {other:?}")),
                    }
                }
                Ok(AstType::Sequence(fields))
            }
            other => Err(format!("unexpected type token {other:?}")),
        }
    }
    fn parse_assign(&mut self) -> Result<TypeAssign, String> {
        let name = match self.bump() {
            Some(Tok::Ident(n)) => n,
            other => return Err(format!("expected type name, got {other:?}")),
        };
        match self.bump() {
            Some(Tok::ColonEq) => {}
            other => return Err(format!("expected ::=, got {other:?}")),
        }
        let ty = self.parse_type()?;
        Ok(TypeAssign { name, ty })
    }
}

pub fn parse_type_assign(input: &str) -> Result<TypeAssign, String> {
    let toks = tokenize(input)?;
    let mut p = Parser { toks, i: 0 };
    let a = p.parse_assign()?;
    if p.i != p.toks.len() {
        return Err("trailing tokens".into());
    }
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_msg() {
        let a = parse_type_assign("Msg ::= SEQUENCE { id INTEGER, body OCTET STRING OPTIONAL }").unwrap();
        assert_eq!(a.name, "Msg");
        match a.ty {
            AstType::Sequence(fs) => {
                assert_eq!(fs.len(), 2);
                assert_eq!(fs[0].name, "id");
                assert!(!fs[0].optional);
                assert_eq!(fs[1].name, "body");
                assert!(fs[1].optional);
                assert_eq!(fs[1].ty, AstType::OctetString);
            }
            _ => panic!("expected sequence"),
        }
    }

    #[test]
    fn parse_integer_alias() {
        let a = parse_type_assign("Age ::= INTEGER").unwrap();
        assert_eq!(a.ty, AstType::Integer);
    }
}
