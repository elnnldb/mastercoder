//! Lab 07-01 — Role matrix vs endpoint policy
//!
//! **WHY:** Detect missing authorization checks in YOUR policy data (not live bypasses).
//! **WORKED EXAMPLE:** roles Admin/User × endpoints; evaluate allow.
//! **HARD MODE:** Wipe; rebuild matrix lookup.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Role(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct EndpointKey {
    pub method: String,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct PolicyMatrix {
    pub allowed: BTreeSet<(Role, EndpointKey)>,
}

impl PolicyMatrix {
    pub fn allows(&self, role: &Role, ep: &EndpointKey) -> bool {
        self.allowed.contains(&(role.clone(), ep.clone()))
    }
}

pub fn sample_matrix() -> PolicyMatrix {
    let mut allowed = BTreeSet::new();
    let admin = Role("admin".into());
    let user = Role("user".into());
    allowed.insert((
        admin.clone(),
        EndpointKey {
            method: "GET".into(),
            path: "/users".into(),
        },
    ));
    allowed.insert((
        admin.clone(),
        EndpointKey {
            method: "PUT".into(),
            path: "/users/{id}/role".into(),
        },
    ));
    allowed.insert((
        user.clone(),
        EndpointKey {
            method: "GET".into(),
            path: "/users/me".into(),
        },
    ));
    // Intentionally: no user → PUT /users/{id}/role (gap detected in lab 02)
    PolicyMatrix { allowed }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_can_list_users() {
        let m = sample_matrix();
        assert!(m.allows(
            &Role("admin".into()),
            &EndpointKey {
                method: "GET".into(),
                path: "/users".into()
            }
        ));
    }

    #[test]
    fn user_cannot_change_roles() {
        let m = sample_matrix();
        assert!(!m.allows(
            &Role("user".into()),
            &EndpointKey {
                method: "PUT".into(),
                path: "/users/{id}/role".into()
            }
        ));
    }
}
