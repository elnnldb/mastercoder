//! Lab 16-02 — SCIM delete / deactivate
//!
//! **WHY:** Offboarding must deactivate or delete; double-delete fails closed.
//! **WORKED EXAMPLE:** UserLifecycle Active → Deactivated → Deleted.
//! **HARD MODE:** Wipe; rebuild deactivate / delete_user.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserLifecycle {
    Active,
    Deactivated,
    Deleted,
}

pub fn deactivate(s: UserLifecycle) -> Result<UserLifecycle, &'static str> {
    match s {
        UserLifecycle::Active => Ok(UserLifecycle::Deactivated),
        _ => Err("not_active"),
    }
}

pub fn delete_user(s: UserLifecycle) -> Result<UserLifecycle, &'static str> {
    match s {
        UserLifecycle::Active | UserLifecycle::Deactivated => Ok(UserLifecycle::Deleted),
        UserLifecycle::Deleted => Err("already_deleted"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deactivate_then_delete() {
        let s = deactivate(UserLifecycle::Active).unwrap();
        assert_eq!(s, UserLifecycle::Deactivated);
        assert_eq!(delete_user(s).unwrap(), UserLifecycle::Deleted);
        assert!(delete_user(UserLifecycle::Deleted).is_err());
    }
}
