//! Lab 08-02 — Role escalation guard
//!
//! **WHY:** Design must forbid self-elevation and peer-grant beyond caller role.
//! **WORKED EXAMPLE:** Editor cannot grant Admin; Admin can grant Editor.
//! **HARD MODE:** Rebuild can_assign from rank table.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Viewer = 1,
    Editor = 2,
    Admin = 3,
}

pub fn rank(r: Role) -> u8 {
    r as u8
}

/// Caller may assign `target` only if caller.rank > target.rank (strict).
pub fn can_assign(caller: Role, target: Role) -> bool {
    rank(caller) > rank(target)
}

pub fn guard_assign(caller: Role, target: Role) -> Result<(), &'static str> {
    if can_assign(caller, target) {
        Ok(())
    } else {
        Err("role_escalation_denied")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_grants_editor() {
        assert!(guard_assign(Role::Admin, Role::Editor).is_ok());
    }

    #[test]
    fn editor_cannot_self_or_admin() {
        assert!(guard_assign(Role::Editor, Role::Editor).is_err());
        assert!(guard_assign(Role::Editor, Role::Admin).is_err());
    }

    #[test]
    fn viewer_cannot_grant() {
        assert!(guard_assign(Role::Viewer, Role::Viewer).is_err());
    }
}
