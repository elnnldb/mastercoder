//! Lab 07-01 — Parse error with offset/span
//!
//! **WHY:** "invalid" without location wastes hours in prod incidents.
//! **WORKED EXAMPLE:** Tokenizer that returns span on failure.
//! **HARD MODE:** Fail closed on unknown token; offsets must be in range.
//!
//! Failure modes: offset-oob · unknown-token · empty-input

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    Number(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseErr {
    pub msg: &'static str,
    pub span: Span,
}

pub fn parse_token(input: &str) -> Result<Tok, ParseErr> {
    let s = input.trim();
    if s.is_empty() {
        return Err(ParseErr {
            msg: "empty-input",
            span: Span { start: 0, end: 0 },
        });
    }
    let start = input.find(s).unwrap_or(0);
    let end = start + s.len();
    if s.chars().all(|c| c.is_ascii_digit()) {
        let n: u64 = s.parse().map_err(|_| ParseErr {
            msg: "number-overflow",
            span: Span { start, end },
        })?;
        return Ok(Tok::Number(n));
    }
    if s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Ok(Tok::Ident(s.to_string()));
    }
    Err(ParseErr {
        msg: "unknown-token",
        span: Span { start, end },
    })
}

pub fn assert_span_in_bounds(input: &str, span: &Span) -> Result<(), &'static str> {
    if span.start > span.end || span.end > input.len() {
        return Err("offset-oob");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ident_and_number() {
        assert_eq!(parse_token(" abc ").unwrap(), Tok::Ident("abc".into()));
        assert_eq!(parse_token("42").unwrap(), Tok::Number(42));
    }

    #[test]
    fn unknown_with_span() {
        let e = parse_token("a-b").unwrap_err();
        assert_eq!(e.msg, "unknown-token");
        assert!(assert_span_in_bounds("a-b", &e.span).is_ok());
    }

    #[test]
    fn empty_and_oob() {
        assert_eq!(parse_token("").unwrap_err().msg, "empty-input");
        assert_eq!(
            assert_span_in_bounds("hi", &Span { start: 0, end: 9 }),
            Err("offset-oob")
        );
    }
}
