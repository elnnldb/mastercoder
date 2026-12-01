//! Lab 02-03 — Associated types
//!
//! **WHY:** Associated types name "the Output of this impl" — one choice per impl. A generic type param on the trait would allow many Outputs per type, which is rarely what `Iterator`/`Parser` want.
//!
//! **WORKED EXAMPLE:** See lab 02-03: `p.parse("42").unwrap(), 42` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
pub trait Parser {
    type Output;
    type Error;
    fn parse(&self, input: &str) -> Result<Self::Output, Self::Error>;
}

pub struct IntParser;

impl Parser for IntParser {
    type Output = i64;
    type Error = String;

    fn parse(&self, input: &str) -> Result<Self::Output, Self::Error> {
        input
            .parse::<i64>()
            .map_err(|e| e.to_string())
    }
}

pub fn parse_all<P: Parser>(p: &P, lines: &[&str]) -> Result<Vec<P::Output>, P::Error> {
    lines.iter().map(|line| p.parse(line)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ints() {
        let p = IntParser;
        assert_eq!(p.parse("42").unwrap(), 42);
        assert!(p.parse("x").is_err());
        assert_eq!(parse_all(&p, &["1", "2"]).unwrap(), vec![1, 2]);
    }
}
