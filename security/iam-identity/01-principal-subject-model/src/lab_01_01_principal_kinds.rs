//! Lab 01-01 — Principal kinds (user / service / device)
//!
//! **WHY:** Mixing human and machine identities without types breaks audit and policy.
//! **WORKED EXAMPLE:** Build Principal with kind + stable id.
//! **HARD MODE:** Wipe; rebuild PrincipalKind + Principal.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrincipalKind {
    User,
    Service,
    Device,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Principal {
    pub kind: PrincipalKind,
    pub id: String,
    pub display: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrincipalError {
    EmptyId,
    EmptyDisplay,
}

pub fn make_principal(kind: PrincipalKind, id: &str, display: &str) -> Result<Principal, PrincipalError> {
    if id.trim().is_empty() {
        return Err(PrincipalError::EmptyId);
    }
    if display.trim().is_empty() {
        return Err(PrincipalError::EmptyDisplay);
    }
    Ok(Principal {
        kind,
        id: id.to_string(),
        display: display.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_user_service_device() {
        let u = make_principal(PrincipalKind::User, "u-1", "Ada").unwrap();
        let s = make_principal(PrincipalKind::Service, "svc-api", "api").unwrap();
        let d = make_principal(PrincipalKind::Device, "dev-9", "laptop").unwrap();
        assert_eq!(u.kind, PrincipalKind::User);
        assert_eq!(s.kind, PrincipalKind::Service);
        assert_eq!(d.kind, PrincipalKind::Device);
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(
            make_principal(PrincipalKind::User, " ", "Ada"),
            Err(PrincipalError::EmptyId)
        );
    }
}
