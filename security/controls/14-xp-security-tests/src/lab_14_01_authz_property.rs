//! Lab 14-01 — Authz deny-by-default property
//!
//! **WHY:** Security tests assert deny-by-default across role×action.
//! **WORKED EXAMPLE:** unknown action always False.
//! **HARD MODE:** Rebuild property checker.
//! DEFENSIVE ONLY.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role { Viewer, Editor, Admin }

fn permissions() -> HashMap<Role, HashSet<&'static str>> {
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

pub fn all_known_actions() -> HashSet<&'static str> {
    let mut out = HashSet::new();
    for perms in permissions().values() {
        out.extend(perms.iter().copied());
    }
    out
}

pub fn deny_by_default_holds(roles: &[Role], actions: &[&str]) -> bool {
    let perms = permissions();
    for role in roles {
        let s = Session {
            user_id: "t".into(),
            role: *role,
            active: true,
        };
        for action in actions {
            let expected = perms.get(role).map(|p| p.contains(action)).unwrap_or(false);
            if authorize(&s, action) != expected {
                return false;
            }
            if !all_known_actions().contains(action) && authorize(&s, action) {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn property() {
        let mut actions: Vec<&str> = all_known_actions().into_iter().collect();
        actions.extend(["launch_nukes", "unknown"]);
        actions.sort();
        assert!(deny_by_default_holds(
            &[Role::Viewer, Role::Editor, Role::Admin],
            &actions
        ));
    }
}
