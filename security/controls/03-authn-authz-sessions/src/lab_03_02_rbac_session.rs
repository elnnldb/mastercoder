//! Lab 03-02 — RBAC + session gate
//!
//! **WHY:** Authn ≠ authz. Sessions carry identity; RBAC gates actions.
//! **WORKED EXAMPLE:** viewer cannot delete; admin can.
//! **HARD MODE:** Rebuild permission matrix blind.
//! DEFENSIVE ONLY.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role { Viewer, Editor, Admin }

pub fn permissions() -> HashMap<Role, HashSet<&'static str>> {
    HashMap::from([
        (Role::Viewer, HashSet::from(["read"])),
        (Role::Editor, HashSet::from(["read", "write"])),
        (Role::Admin, HashSet::from(["read", "write", "delete", "admin"])),
    ])
}

#[derive(Debug, Clone)]
pub struct Session {
    pub user_id: String,
    pub role: Role,
    pub active: bool,
}

pub fn authorize(session: &Session, action: &str) -> bool {
    if !session.active {
        return false;
    }
    permissions()
        .get(&session.role)
        .map(|p| p.contains(action))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_read_only() {
        let s = Session { user_id: "u1".into(), role: Role::Viewer, active: true };
        assert!(authorize(&s, "read"));
        assert!(!authorize(&s, "delete"));
    }

    #[test]
    fn admin_and_inactive() {
        let mut s = Session { user_id: "u2".into(), role: Role::Admin, active: true };
        assert!(authorize(&s, "delete"));
        s.active = false;
        assert!(!authorize(&s, "read"));
    }
}
