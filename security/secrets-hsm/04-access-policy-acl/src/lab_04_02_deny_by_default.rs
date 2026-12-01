//! Lab 04-02 — Deny-by-default ACL check
//!
//! **WHY:** Fail closed: missing rule means deny; Deny beats Read/Write.
//! **WORKED EXAMPLE:** allow() requires Cap matching requested operation.
//! **HARD MODE:** Wipe; rebuild allow from Cap + Op alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    Read,
    Write,
    Deny,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Read,
    Write,
}

#[derive(Debug, Default)]
pub struct Acl {
    rules: HashMap<(String, String), Cap>,
}

impl Acl {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, identity: &str, path: &str, cap: Cap) {
        self.rules.insert((identity.into(), path.into()), cap);
    }

    pub fn allow(&self, identity: &str, path: &str, op: Op) -> bool {
        match self.rules.get(&(identity.into(), path.into())).copied().unwrap_or(Cap::Deny) {
            Cap::Deny => false,
            Cap::Read => matches!(op, Op::Read),
            Cap::Write => matches!(op, Op::Read | Op::Write),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_by_default() {
        let acl = Acl::new();
        assert!(!acl.allow("u", "p", Op::Read));
    }

    #[test]
    fn write_implies_read() {
        let mut acl = Acl::new();
        acl.set("u", "p", Cap::Write);
        assert!(acl.allow("u", "p", Op::Read));
        assert!(acl.allow("u", "p", Op::Write));
    }

    #[test]
    fn explicit_deny_blocks() {
        let mut acl = Acl::new();
        acl.set("u", "p", Cap::Deny);
        assert!(!acl.allow("u", "p", Op::Read));
    }
}
