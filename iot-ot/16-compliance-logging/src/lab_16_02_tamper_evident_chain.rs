//! Lab 16-02 — Tamper-evident hash chain
//!
//! **WHY:** Hash-chained audit entries make silent edits detectable.
//! **WORKED EXAMPLE:** tamper middle entry → verify fails.
//! **HARD MODE:** Wipe; add signatures; teach WORM storage.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn digest(s: &str) -> String {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    format!("{:016x}", h.finish())
}

pub struct HashChain {
    pub entries: Vec<(String, String)>,
}

impl Default for HashChain {
    fn default() -> Self { Self::new() }
}

impl HashChain {
    pub fn new() -> Self { Self { entries: Vec::new() } }
    pub fn append(&mut self, payload: &str) -> String {
        let prev = self.entries.last().map(|(_, h)| h.as_str()).unwrap_or("GENESIS");
        let h = digest(&format!("{prev}:{payload}"));
        self.entries.push((payload.to_string(), h.clone()));
        h
    }
    pub fn verify(&self) -> bool {
        let mut prev = "GENESIS".to_string();
        for (payload, h) in &self.entries {
            let expect = digest(&format!("{prev}:{payload}"));
            if h != &expect {
                return false;
            }
            prev = h.clone();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chain() {
        let mut c = HashChain::new();
        c.append("a");
        c.append("b");
        assert!(c.verify());
        let old_hash = c.entries[0].1.clone();
        c.entries[0] = ("TAMPER".into(), old_hash);
        assert!(!c.verify());
    }
}

