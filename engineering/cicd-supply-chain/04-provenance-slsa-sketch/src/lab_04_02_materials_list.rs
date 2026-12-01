//! Lab 04-02 — materials list
//!
//! **WHY:** Provenance materials list source digests consumed by the build.
//! **WORKED EXAMPLE:** Require non-empty materials with digests.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    pub uri: String,
    pub digest: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatError {
    EmptyList,
    MissingDigest,
    MissingUri,
}

pub fn validate_materials(mats: &[Material]) -> Result<(), MatError> {
    if mats.is_empty() {
        return Err(MatError::EmptyList);
    }
    for m in mats {
        if m.uri.is_empty() {
            return Err(MatError::MissingUri);
        }
        if m.digest.is_empty() {
            return Err(MatError::MissingDigest);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_materials() {
        let m = vec![Material {
            uri: "git+https://example/repo@main".into(),
            digest: "a".repeat(64),
        }];
        assert!(validate_materials(&m).is_ok());
    }

    #[test]
    fn empty_fails() {
        assert_eq!(validate_materials(&[]), Err(MatError::EmptyList));
    }
}

