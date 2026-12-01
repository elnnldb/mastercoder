//! Lab 02-01 — Role allow gate
//!
//! **WHY:** Actions declare allowed roles; principal must hold at least one.
//! **WORKED EXAMPLE:** Intersection of held roles with allowed roles.
//! **HARD MODE:** Wipe; rebuild role_allow.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Viewer,
    Editor,
    Admin,
}

pub fn role_allow(held: &[Role], allowed: &[Role]) -> Result<(), &'static str> {
    if held.iter().any(|r| allowed.contains(r)) {
        Ok(())
    } else {
        Err("role_denied")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_or_editor() {
        let allowed = [Role::Admin, Role::Editor];
        assert!(role_allow(&[Role::Editor], &allowed).is_ok());
        assert!(role_allow(&[Role::Viewer], &allowed).is_err());
    }
}
