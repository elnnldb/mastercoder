//! Lab 01-02 — Known selector registry
//!
//! **WHY:** Routers and facades often allow-list selectors. Unknown 4-byte
//! prefixes must hard-fail rather than fall through to a default handler.
//! **WORKED EXAMPLE:** Register `balanceOf(address)` → lookup succeeds; random
//! bytes → `UnknownSelector`.
//! **HARD MODE:** Wipe; rebuild SelectorRegistry with insert/lookup/err.

use crate::lab_01_01_selector::{selector_from_sig, toy_digest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnownErr {
    UnknownSelector([u8; 4]),
    DuplicateSelector([u8; 4]),
    EmptyName,
}

#[derive(Debug, Default, Clone)]
pub struct SelectorRegistry {
    entries: Vec<(String, [u8; 4])>,
}

impl SelectorRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_sig(&mut self, sig: &str) -> Result<[u8; 4], KnownErr> {
        if sig.trim().is_empty() {
            return Err(KnownErr::EmptyName);
        }
        let sel = selector_from_sig(sig).map_err(|_| KnownErr::EmptyName)?;
        if self.entries.iter().any(|(_, s)| *s == sel) {
            return Err(KnownErr::DuplicateSelector(sel));
        }
        self.entries.push((sig.to_string(), sel));
        Ok(sel)
    }

    pub fn lookup(&self, sel: [u8; 4]) -> Result<&str, KnownErr> {
        self.entries
            .iter()
            .find(|(_, s)| *s == sel)
            .map(|(n, _)| n.as_str())
            .ok_or(KnownErr::UnknownSelector(sel))
    }

    pub fn contains(&self, sel: [u8; 4]) -> bool {
        self.lookup(sel).is_ok()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Compatibility: true if `sel` is in the allow slice.
pub fn known(sel: [u8; 4], allow: &[[u8; 4]]) -> bool {
    allow.iter().any(|a| *a == sel)
}

/// Fixed test-vector map: name → toy selector (for offline checks).
pub fn fixed_vector(name: &str) -> Option<[u8; 4]> {
    let digest = toy_digest(name.as_bytes());
    Some([digest[0], digest[1], digest[2], digest[3]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_and_lookup() {
        let mut r = SelectorRegistry::new();
        let sel = r.register_sig("balanceOf(address)").unwrap();
        assert_eq!(r.lookup(sel).unwrap(), "balanceOf(address)");
        assert!(r.contains(sel));
        assert!(known(sel, &[sel]));
        assert_eq!(fixed_vector("balanceOf(address)"), Some(sel));
    }

    #[test]
    fn unknown_and_duplicate() {
        let mut r = SelectorRegistry::new();
        r.register_sig("foo()").unwrap();
        assert!(matches!(
            r.register_sig("foo()"),
            Err(KnownErr::DuplicateSelector(_))
        ));
        assert!(matches!(
            r.lookup([0xff, 0xfe, 0xfd, 0xfc]),
            Err(KnownErr::UnknownSelector(_))
        ));
        assert!(!known([9, 9, 9, 9], &[[1, 2, 3, 4]]));
    }
}
