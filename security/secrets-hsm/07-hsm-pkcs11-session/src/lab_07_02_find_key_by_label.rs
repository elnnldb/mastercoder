//! Lab 07-02 — Find key by label
//!
//! **WHY:** Objects are located by attributes (label); handles stay inside the HSM.
//! **WORKED EXAMPLE:** find_key returns Handle, never raw key bytes.
//! **HARD MODE:** Wipe; rebuild Token from label→handle map alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Handle(pub u64);

#[derive(Debug, Default)]
pub struct Token {
    labels: HashMap<String, Handle>,
    next: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindError {
    NotLoggedIn,
    NotFound,
    EmptyLabel,
}

impl Token {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_for_test(&mut self, label: &str) -> Handle {
        self.next += 1;
        let h = Handle(self.next);
        self.labels.insert(label.into(), h);
        h
    }

    pub fn find_key(&self, logged_in: bool, label: &str) -> Result<Handle, FindError> {
        if !logged_in {
            return Err(FindError::NotLoggedIn);
        }
        if label.trim().is_empty() {
            return Err(FindError::EmptyLabel);
        }
        self.labels.get(label).copied().ok_or(FindError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_label() {
        let mut t = Token::new();
        let h = t.register_for_test("app-kek");
        assert_eq!(t.find_key(true, "app-kek").unwrap(), h);
    }

    #[test]
    fn requires_login() {
        let mut t = Token::new();
        t.register_for_test("app-kek");
        assert_eq!(t.find_key(false, "app-kek"), Err(FindError::NotLoggedIn));
    }
}
