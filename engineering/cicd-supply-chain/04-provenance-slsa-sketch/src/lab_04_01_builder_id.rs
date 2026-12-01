//! Lab 04-01 — builder id
//!
//! **WHY:** SLSA provenance names the builder identity.
//! **WORKED EXAMPLE:** Parse/validate builder id URI shape.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuilderId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuilderError {
    Empty,
    NotHttps,
}

pub fn parse_builder_id(s: &str) -> Result<BuilderId, BuilderError> {
    if s.is_empty() {
        return Err(BuilderError::Empty);
    }
    if !s.starts_with("https://") {
        return Err(BuilderError::NotHttps);
    }
    Ok(BuilderId(s.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_ok() {
        assert!(parse_builder_id("https://ci.example/builders/github").is_ok());
    }

    #[test]
    fn rejects() {
        assert_eq!(parse_builder_id(""), Err(BuilderError::Empty));
        assert_eq!(parse_builder_id("http://ci"), Err(BuilderError::NotHttps));
    }
}

