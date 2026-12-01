//! Lab 02-02 — attestation envelope
//!
//! **WHY:** Attestations bind digest + predicate type + subject.
//! **WORKED EXAMPLE:** Require envelope fields before trust.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestationEnvelope {
    pub subject_digest: String,
    pub predicate_type: String,
    pub builder_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvError {
    MissingDigest,
    MissingPredicate,
    MissingBuilder,
}

pub fn validate_envelope(e: &AttestationEnvelope) -> Result<(), EnvError> {
    if e.subject_digest.is_empty() {
        return Err(EnvError::MissingDigest);
    }
    if e.predicate_type.is_empty() {
        return Err(EnvError::MissingPredicate);
    }
    if e.builder_id.is_empty() {
        return Err(EnvError::MissingBuilder);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_ok() {
        let e = AttestationEnvelope {
            subject_digest: "a".repeat(64),
            predicate_type: "https://slsa.dev/provenance/v1".into(),
            builder_id: "https://ci.example/builder".into(),
        };
        assert!(validate_envelope(&e).is_ok());
    }

    #[test]
    fn missing_fields_fail() {
        let e = AttestationEnvelope {
            subject_digest: String::new(),
            predicate_type: "p".into(),
            builder_id: "b".into(),
        };
        assert_eq!(validate_envelope(&e), Err(EnvError::MissingDigest));
    }
}

