//! Lab 00-01 — Trust anchor pin
//!
//! **WHY:** Without a pinned trust anchor, "validation" means nothing.
//! **WORKED EXAMPLE:** Accept leaf only if issuer matches a known TrustAnchor id.
//! **HARD MODE:** Wipe; rebuild from TrustAnchor + ValidateError alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustAnchor {
    pub id: String,
    pub subject: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeafCert {
    pub serial: u64,
    pub issuer: String,
    pub subject: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidateError {
    UnknownIssuer,
    EmptyAnchor,
}

pub fn pin_anchor(id: &str, subject: &str) -> Result<TrustAnchor, ValidateError> {
    if id.trim().is_empty() || subject.trim().is_empty() {
        return Err(ValidateError::EmptyAnchor);
    }
    Ok(TrustAnchor {
        id: id.to_string(),
        subject: subject.to_string(),
    })
}

pub fn validate_against_anchor(leaf: &LeafCert, anchor: &TrustAnchor) -> Result<(), ValidateError> {
    if leaf.issuer == anchor.subject {
        Ok(())
    } else {
        Err(ValidateError::UnknownIssuer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_and_validates() {
        let a = pin_anchor("root-1", "CN=Root").unwrap();
        let leaf = LeafCert {
            serial: 1,
            issuer: "CN=Root".into(),
            subject: "CN=Leaf".into(),
        };
        assert!(validate_against_anchor(&leaf, &a).is_ok());
    }

    #[test]
    fn unknown_issuer_fails() {
        let a = pin_anchor("root-1", "CN=Root").unwrap();
        let leaf = LeafCert {
            serial: 2,
            issuer: "CN=Evil".into(),
            subject: "CN=Leaf".into(),
        };
        assert_eq!(validate_against_anchor(&leaf, &a), Err(ValidateError::UnknownIssuer));
    }

    #[test]
    fn empty_anchor_rejected() {
        assert_eq!(pin_anchor(" ", "CN=Root"), Err(ValidateError::EmptyAnchor));
    }
}
