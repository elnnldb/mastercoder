//! Lab 04-02 — Role-based access control façade
//!
//! **WHY:** Beyond Ownable, many contracts grant named roles (admin, minter).
//! Grant/revoke must reject zero addresses and unknown roles on check.
//! **WORKED EXAMPLE:** grant `admin` to `0xa` → `has_role` true; revoke clears.
//! **HARD MODE:** Wipe; rebuild RoleStore with grant/revoke/require.

use crate::lab_04_01_only_owner::{is_zero, AuthErr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleErr {
    Auth(AuthErr),
    MissingRole { account: String, role: String },
    UnknownRole(String),
}

#[derive(Debug, Default, Clone)]
pub struct RoleStore {
    /// role → accounts holding it
    grants: Vec<(String, Vec<String>)>,
}

impl RoleStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn idx(&self, role: &str) -> Option<usize> {
        self.grants.iter().position(|(r, _)| r == role)
    }

    pub fn grant(&mut self, role: &str, account: &str) -> Result<(), RoleErr> {
        if role.trim().is_empty() {
            return Err(RoleErr::UnknownRole(role.into()));
        }
        if is_zero(account) {
            return Err(RoleErr::Auth(AuthErr::ZeroAddress));
        }
        match self.idx(role) {
            Some(i) => {
                if !self.grants[i].1.iter().any(|a| a == account) {
                    self.grants[i].1.push(account.to_string());
                }
            }
            None => self.grants.push((role.to_string(), vec![account.to_string()])),
        }
        Ok(())
    }

    pub fn revoke(&mut self, role: &str, account: &str) -> Result<(), RoleErr> {
        let i = self.idx(role).ok_or_else(|| RoleErr::UnknownRole(role.into()))?;
        self.grants[i].1.retain(|a| a != account);
        Ok(())
    }

    pub fn has(&self, role: &str, account: &str) -> bool {
        self.idx(role)
            .map(|i| self.grants[i].1.iter().any(|a| a == account))
            .unwrap_or(false)
    }

    pub fn require(&self, role: &str, account: &str) -> Result<(), RoleErr> {
        if self.has(role, account) {
            Ok(())
        } else {
            Err(RoleErr::MissingRole {
                account: account.into(),
                role: role.into(),
            })
        }
    }
}

/// Compatibility: any of `roles` equals `need`.
pub fn has_role(roles: &[&str], need: &str) -> bool {
    roles.iter().any(|r| *r == need)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grant_require_revoke() {
        let mut s = RoleStore::new();
        s.grant("admin", "0xa").unwrap();
        assert!(s.has("admin", "0xa"));
        assert!(s.require("admin", "0xa").is_ok());
        s.revoke("admin", "0xa").unwrap();
        assert!(!s.has("admin", "0xa"));
        assert!(has_role(&["admin", "minter"], "admin"));
    }

    #[test]
    fn rejects_zero_and_missing() {
        let mut s = RoleStore::new();
        assert!(matches!(
            s.grant("admin", "0x0"),
            Err(RoleErr::Auth(AuthErr::ZeroAddress))
        ));
        assert!(matches!(
            s.require("admin", "0xa"),
            Err(RoleErr::MissingRole { .. })
        ));
        assert!(!has_role(&["minter"], "admin"));
    }
}
