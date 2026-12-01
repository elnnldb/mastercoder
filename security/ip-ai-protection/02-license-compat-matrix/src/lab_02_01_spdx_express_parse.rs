//! Lab 02-01 — SPDX express parse
//!
//! **WHY:** Compatibility checks need a normalized SPDX expression sketch.
//! **WORKED EXAMPLE:** Parse "A OR B" / "A AND B" into Expr tree (host sketch).
//! **HARD MODE:** Wipe; rebuild Expr + parse_spdx_express.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    License(String),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    Unsupported,
}

pub fn parse_spdx_express(s: &str) -> Result<Expr, ParseError> {
    let t = s.trim();
    if t.is_empty() {
        return Err(ParseError::Empty);
    }
    if let Some((a, b)) = t.split_once(" OR ") {
        return Ok(Expr::Or(
            Box::new(parse_spdx_express(a)?),
            Box::new(parse_spdx_express(b)?),
        ));
    }
    if let Some((a, b)) = t.split_once(" AND ") {
        return Ok(Expr::And(
            Box::new(parse_spdx_express(a)?),
            Box::new(parse_spdx_express(b)?),
        ));
    }
    if t.contains(' ') {
        return Err(ParseError::Unsupported);
    }
    Ok(Expr::License(t.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_and_or() {
        assert_eq!(
            parse_spdx_express("MIT").unwrap(),
            Expr::License("MIT".into())
        );
        let e = parse_spdx_express("MIT OR Apache-2.0").unwrap();
        assert!(matches!(e, Expr::Or(_, _)));
        let e = parse_spdx_express("MIT AND GPL-3.0-only").unwrap();
        assert!(matches!(e, Expr::And(_, _)));
    }

    #[test]
    fn empty_fails() {
        assert_eq!(parse_spdx_express("  "), Err(ParseError::Empty));
    }
}
