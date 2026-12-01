//! Lab 16-01 — Primary → fallback on error
//!
//! **WHY:** Model routing fails over when primary returns an error.
//! **WORKED EXAMPLE:** Router tries primary, then fallback (fixtures/mocks).
//! **HARD MODE:** Wipe; rebuild route_with_fallback.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    Unavailable,
    InvalidResponse,
}

pub type ModelFn = fn(&str) -> Result<String, ModelError>;

pub fn route_with_fallback(
    prompt: &str,
    primary: ModelFn,
    fallback: ModelFn,
) -> Result<(String, &'static str), ModelError> {
    match primary(prompt) {
        Ok(out) => Ok((out, "primary")),
        Err(_) => fallback(prompt).map(|out| (out, "fallback")),
    }
}

fn primary_ok(_p: &str) -> Result<String, ModelError> {
    Ok("from-primary".into())
}

fn primary_fail(_p: &str) -> Result<String, ModelError> {
    Err(ModelError::Unavailable)
}

fn fallback_ok(_p: &str) -> Result<String, ModelError> {
    Ok("from-fallback".into())
}

fn fallback_fail(_p: &str) -> Result<String, ModelError> {
    Err(ModelError::Unavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_primary_when_ok() {
        let (out, which) = route_with_fallback("hi", primary_ok, fallback_ok).unwrap();
        assert_eq!(out, "from-primary");
        assert_eq!(which, "primary");
    }

    #[test]
    fn falls_back_on_error() {
        let (out, which) = route_with_fallback("hi", primary_fail, fallback_ok).unwrap();
        assert_eq!(out, "from-fallback");
        assert_eq!(which, "fallback");
    }

    #[test]
    fn both_fail() {
        assert!(route_with_fallback("hi", primary_fail, fallback_fail).is_err());
    }
}
