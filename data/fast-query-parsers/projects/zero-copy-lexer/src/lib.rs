//! Zero-copy lexer — tokens borrow the source via Span.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn resolve<'a>(self, src: &'a str) -> &'a str {
        &src[self.start..self.end]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokKind {
    Ident,
    Op,
    String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LexErr {
    Unexpected { at: usize },
    UnterminatedString { at: usize },
    BadEscape { at: usize },
}

pub fn lex<'a>(src: &'a str) -> Result<Vec<Token>, LexErr> {
    let b = src.as_bytes();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < b.len() {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let start = i;
        let c = b[i];
        if c.is_ascii_alphabetic() || c == b'_' {
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Token {
                kind: TokKind::Ident,
                span: Span { start, end: i },
            });
            continue;
        }
        if c == b'"' {
            i += 1;
            while i < b.len() {
                match b[i] {
                    b'"' => {
                        i += 1;
                        out.push(Token {
                            kind: TokKind::String,
                            span: Span { start, end: i },
                        });
                        break;
                    }
                    b'\\' => {
                        i += 1;
                        if i >= b.len() || !matches!(b[i], b'"' | b'\\' | b'n' | b't') {
                            return Err(LexErr::BadEscape { at: i.saturating_sub(1) });
                        }
                        i += 1;
                    }
                    _ => i += 1,
                }
            }
            if out.last().map(|t| t.kind) != Some(TokKind::String) {
                return Err(LexErr::UnterminatedString { at: start });
            }
            continue;
        }
        if matches!(c, b'=' | b'(' | b')' | b',' ) {
            i += 1;
            out.push(Token {
                kind: TokKind::Op,
                span: Span { start, end: i },
            });
            continue;
        }
        return Err(LexErr::Unexpected { at: i });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_source() {
        let src = r#"project = "DEMO""#;
        let toks = lex(src).unwrap();
        assert_eq!(toks.len(), 3);
        assert_eq!(toks[0].span.resolve(src), "project");
        assert_eq!(toks[0].span.resolve(src).as_ptr(), src.as_ptr());
        assert_eq!(toks[1].span.resolve(src), "=");
        assert_eq!(toks[2].kind, TokKind::String);
    }

    #[test]
    fn rejects_unknown() {
        assert_eq!(lex("a @ b"), Err(LexErr::Unexpected { at: 2 }));
    }
}
