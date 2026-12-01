//! Lab 06-02 — Role RBAC on route
//!
//! **WHY:** Some routes are role-gated (admin vs user).
//! **WORKED EXAMPLE:** Role allow-list per route.
//! **HARD MODE:** Wipe; rebuild RBAC check.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Operator,
    Admin,
}

pub fn role_allowed(user_roles: &[Role], allowed: &[Role]) -> bool {
    user_roles.iter().any(|r| allowed.contains(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_route() {
        let allowed = [Role::Admin];
        assert!(role_allowed(&[Role::Admin], &allowed));
        assert!(!role_allowed(&[Role::User], &allowed));
        assert!(role_allowed(&[Role::User, Role::Admin], &allowed));
    }
}
