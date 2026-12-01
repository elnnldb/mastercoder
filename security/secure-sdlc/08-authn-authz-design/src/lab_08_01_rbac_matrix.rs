//! Lab 08-01 — RBAC matrix checks
//!
//! **WHY:** Authz design is a role×action matrix evaluated deny-by-default.
//! **WORKED EXAMPLE:** viewer cannot delete; admin can.
//! **HARD MODE:** Rebuild matrix from policy rows.
//! DEFENSIVE ONLY — design-phase authz.

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Viewer,
    Editor,
    Admin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Read,
    Write,
    Delete,
    ManageUsers,
}

pub fn matrix() -> HashSet<(Role, Action)> {
    use Action::*;
    use Role::*;
    HashSet::from([
        (Viewer, Read),
        (Editor, Read),
        (Editor, Write),
        (Admin, Read),
        (Admin, Write),
        (Admin, Delete),
        (Admin, ManageUsers),
    ])
}

pub fn allowed(role: Role, action: Action) -> bool {
    matrix().contains(&(role, action))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_read_only() {
        assert!(allowed(Role::Viewer, Action::Read));
        assert!(!allowed(Role::Viewer, Action::Write));
        assert!(!allowed(Role::Viewer, Action::Delete));
    }

    #[test]
    fn admin_manage() {
        assert!(allowed(Role::Admin, Action::ManageUsers));
        assert!(allowed(Role::Admin, Action::Delete));
    }
}
