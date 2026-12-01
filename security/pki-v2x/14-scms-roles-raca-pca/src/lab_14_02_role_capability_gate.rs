//! Lab 14-02 — Role capability gate
//!
//! **WHY:** Only PCA issues pseudonym batches; LA never issues air certs.
//! **WORKED EXAMPLE:** Gate Action by ScmsRole.
//! **HARD MODE:** Wipe; rebuild Action + allow alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScmsRole {
    Ra,
    Ca,
    Pca,
    La,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    RegisterDevice,
    IssueEnrollment,
    IssuePseudonymBatch,
    StoreLinkageShare,
}

pub fn allow(role: ScmsRole, action: Action) -> bool {
    matches!(
        (role, action),
        (ScmsRole::Ra, Action::RegisterDevice)
            | (ScmsRole::Ca, Action::IssueEnrollment)
            | (ScmsRole::Pca, Action::IssuePseudonymBatch)
            | (ScmsRole::La, Action::StoreLinkageShare)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pca_issues_batch() {
        assert!(allow(ScmsRole::Pca, Action::IssuePseudonymBatch));
        assert!(!allow(ScmsRole::La, Action::IssuePseudonymBatch));
    }

    #[test]
    fn ra_registers_only() {
        assert!(allow(ScmsRole::Ra, Action::RegisterDevice));
        assert!(!allow(ScmsRole::Ra, Action::IssueEnrollment));
    }
}
