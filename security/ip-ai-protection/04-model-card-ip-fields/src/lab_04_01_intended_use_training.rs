//! Lab 04-01 — Intended use + training summary
//!
//! **WHY:** Model cards need IP-relevant fields: intended use and training summary.
//! **WORKED EXAMPLE:** ModelCardIpFields validate non-empty intended_use + training_summary.
//! **HARD MODE:** Wipe; rebuild ModelCardIpFields + validate_ip_fields.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelCardIpFields {
    pub intended_use: String,
    pub training_summary: String,
    pub restrictions: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardError {
    MissingIntendedUse,
    MissingTrainingSummary,
}

pub fn validate_ip_fields(c: &ModelCardIpFields) -> Result<(), CardError> {
    if c.intended_use.trim().is_empty() {
        return Err(CardError::MissingIntendedUse);
    }
    if c.training_summary.trim().is_empty() {
        return Err(CardError::MissingTrainingSummary);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_core_fields() {
        let bad = ModelCardIpFields {
            intended_use: "".into(),
            training_summary: "public CC data".into(),
            restrictions: "no medical".into(),
        };
        assert_eq!(validate_ip_fields(&bad), Err(CardError::MissingIntendedUse));
    }

    #[test]
    fn ok_when_present() {
        let ok = ModelCardIpFields {
            intended_use: "research".into(),
            training_summary: "licensed corpora".into(),
            restrictions: "no redistribution of weights".into(),
        };
        assert!(validate_ip_fields(&ok).is_ok());
    }
}
