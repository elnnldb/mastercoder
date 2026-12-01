//! Lab 04-01 — Identity → path capability
//!
//! **WHY:** Policies bind identities to path capabilities (read/write/deny).
//! **WORKED EXAMPLE:** capability lookup for identity+path.
//! **HARD MODE:** Wipe; rebuild Policy from Cap enum alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cap {
    Read,
    Write,
    Deny,
}

#[derive(Debug, Default)]
pub struct Policy {
    // identity -> (path -> cap)
    rules: HashMap<String, HashMap<String, Cap>>,
}

impl Policy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn grant(&mut self, identity: &str, path: &str, cap: Cap) {
        self.rules
            .entry(identity.to_string())
            .or_default()
            .insert(path.to_string(), cap);
    }

    pub fn capability(&self, identity: &str, path: &str) -> Cap {
        self.rules
            .get(identity)
            .and_then(|m| m.get(path).copied())
            .unwrap_or(Cap::Deny)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grants_read() {
        let mut p = Policy::new();
        p.grant("app-a", "secret/app-a/*", Cap::Read);
        assert_eq!(p.capability("app-a", "secret/app-a/*"), Cap::Read);
    }

    #[test]
    fn unknown_is_deny() {
        let p = Policy::new();
        assert_eq!(p.capability("nobody", "secret/x"), Cap::Deny);
    }
}
