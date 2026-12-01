//! Lab 14-02 — Reject malformed inputs
//!
//! **WHY:** Fuzz-style security tests prove parsers/validators fail closed.
//! **WORKED EXAMPLE:** overlong, null bytes, empty → reject.
//! **HARD MODE:** Rebuild validator suite.
//! DEFENSIVE ONLY.

#[derive(Debug)]
pub struct ValidationError(pub &'static str);

pub fn validate_username(name: &str) -> Result<&str, ValidationError> {
    if name.is_empty() || name.len() > 32 {
        return Err(ValidationError("length"));
    }
    if name.contains('\0') || name.chars().any(|c| (c as u32) < 32) {
        return Err(ValidationError("control"));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(ValidationError("charset"));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject() {
        for bad in ["", &"a".repeat(33), "bob\0", "bob!", "x y"] {
            assert!(validate_username(bad).is_err(), "should reject {bad:?}");
        }
    }

    #[test]
    fn ok() {
        assert_eq!(validate_username("Alice1").unwrap(), "Alice1");
    }
}
