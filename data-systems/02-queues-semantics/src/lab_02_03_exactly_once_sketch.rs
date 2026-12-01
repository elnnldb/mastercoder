//! Lab 02-03 — Exactly-once via idempotency key
//!
//! **WHY:** True EOS is rare; effect-once via idempotency keys is the practical sketch.
//! **WORKED EXAMPLE:** same key processed twice → side effect once.
//! **HARD MODE:** Wipe; combine with at-least-once; explain end-to-end EOS myths.

use std::collections::HashSet;
use std::hash::Hash;

pub struct IdempotentProcessor<K> {
    seen: HashSet<K>,
    pub effects: usize,
}

impl<K: Eq + Hash + Clone> Default for IdempotentProcessor<K> {
    fn default() -> Self { Self::new() }
}

impl<K: Eq + Hash + Clone> IdempotentProcessor<K> {
    pub fn new() -> Self { Self { seen: HashSet::new(), effects: 0 } }
    pub fn process<T, F: FnOnce(&T)>(&mut self, key: K, payload: &T, effect: F) -> bool {
        if self.seen.contains(&key) {
            return false;
        }
        effect(payload);
        self.seen.insert(key);
        self.effects += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn effect_once() {
        let mut p = IdempotentProcessor::new();
        let mut out = Vec::new();
        assert!(p.process("k1".to_string(), &10, |x| out.push(*x)));
        assert!(!p.process("k1".to_string(), &10, |x| out.push(*x)));
        assert_eq!(out, vec![10]);
        assert_eq!(p.effects, 1);
    }
}
