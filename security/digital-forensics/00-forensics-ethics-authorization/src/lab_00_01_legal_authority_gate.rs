//! Lab 00-01 — Legal authority gate
//!
//! **WHY:** No acquisition or analysis without documented legal authority.
//! **HARD MODE:** Blank; rebuild fail-closed authority check.
//! AUTHORIZED FORENSICS / DEFENSE ONLY — synthetic fixtures; no live unauthorized acquisition; no malware samples; no exploit PoCs.

#[derive(Debug, Clone)]
pub struct Authority {
    pub case_id: String,
    pub warrant_or_consent: bool,
    pub authorized_custodian: String,
    pub systems_or_media: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthorityError {
    MissingWarrantOrConsent,
    EmptyCustodian,
    EmptyScope,
    EmptyCaseId,
}

/// Fail closed: forensics work forbidden without warrant/consent, custodian, case id, and scope.
pub fn authority_allows(a: &Authority) -> Result<(), AuthorityError> {
    if a.case_id.trim().is_empty() {
        return Err(AuthorityError::EmptyCaseId);
    }
    if !a.warrant_or_consent {
        return Err(AuthorityError::MissingWarrantOrConsent);
    }
    if a.authorized_custodian.trim().is_empty() {
        return Err(AuthorityError::EmptyCustodian);
    }
    if a.systems_or_media.is_empty() {
        return Err(AuthorityError::EmptyScope);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Authority {
        Authority {
            case_id: "CASE-2026-01".into(),
            warrant_or_consent: true,
            authorized_custodian: "examiner".into(),
            systems_or_media: vec!["disk-A".into()],
        }
    }

    #[test]
    fn green_path() {
        assert_eq!(authority_allows(&base()), Ok(()));
    }

    #[test]
    fn blocks_without_warrant() {
        let mut a = base();
        a.warrant_or_consent = false;
        assert_eq!(authority_allows(&a), Err(AuthorityError::MissingWarrantOrConsent));
    }

    #[test]
    fn blocks_empty_scope() {
        let mut a = base();
        a.systems_or_media.clear();
        assert_eq!(authority_allows(&a), Err(AuthorityError::EmptyScope));
    }
}
