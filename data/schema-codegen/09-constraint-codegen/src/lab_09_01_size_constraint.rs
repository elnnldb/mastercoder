//! Lab 09-01 — SIZE constraint → validation helper emit
//!
//! **WHY:** SIZE(1..32) must become a runtime check in generated codecs.
//! **WORKED EXAMPLE:** emit `fn check_size(n: usize) -> bool { n >= 1 && n <= 32 }`.
//! **HARD MODE:** Rebuild; reject inverted bounds.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizeConstraint {
    pub min: usize,
    pub max: usize,
}

pub fn parse_size(min: usize, max: usize) -> Result<SizeConstraint, String> {
    if min > max {
        return Err("SIZE min > max".into());
    }
    Ok(SizeConstraint { min, max })
}

pub fn emit_rust_size_check(name: &str, c: SizeConstraint) -> String {
    format!(
        "pub fn check_{name}_size(n: usize) -> bool {{ n >= {} && n <= {} }}\n",
        c.min, c.max
    )
}

pub fn validate_len(c: SizeConstraint, n: usize) -> bool {
    n >= c.min && n <= c.max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_ok() {
        let c = parse_size(1, 32).unwrap();
        assert!(validate_len(c, 1));
        assert!(validate_len(c, 32));
        assert!(!validate_len(c, 0));
        assert!(!validate_len(c, 33));
        let code = emit_rust_size_check("body", c);
        assert!(code.contains("n >= 1 && n <= 32"));
    }

    #[test]
    fn inverted() {
        assert!(parse_size(5, 1).is_err());
    }
}
