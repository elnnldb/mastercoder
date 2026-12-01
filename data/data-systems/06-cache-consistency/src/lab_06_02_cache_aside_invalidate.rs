//! Lab 06-02 — Cache-aside + invalidate
//!
//! **WHY:** Cache-aside reads populate lazily; writes must invalidate or serve ghosts.
//! **WORKED EXAMPLE:** stale cache cleared on write; next read reloads store.
//! **HARD MODE:** Wipe; race invalidate vs fill; teach stampede after invalidation.

use std::collections::HashMap;
use std::hash::Hash;

pub struct CacheAside<K, V> {
    pub store: HashMap<K, V>,
    pub cache: HashMap<K, V>,
    pub loads: usize,
}

impl<K: Eq + Hash + Clone, V: Clone> Default for CacheAside<K, V> {
    fn default() -> Self { Self::new() }
}

impl<K: Eq + Hash + Clone, V: Clone> CacheAside<K, V> {
    pub fn new() -> Self { Self { store: HashMap::new(), cache: HashMap::new(), loads: 0 } }
    pub fn get(&mut self, key: &K) -> Option<V> {
        if let Some(v) = self.cache.get(key) {
            return Some(v.clone());
        }
        let v = self.store.get(key)?.clone();
        self.loads += 1;
        self.cache.insert(key.clone(), v.clone());
        Some(v)
    }
    pub fn write(&mut self, key: K, value: V) {
        self.store.insert(key.clone(), value);
        self.cache.remove(&key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalidate() {
        let mut c = CacheAside::new();
        c.store.insert("a".to_string(), 1);
        assert_eq!(c.get(&"a".to_string()), Some(1));
        assert_eq!(c.loads, 1);
        c.write("a".to_string(), 2);
        assert!(!c.cache.contains_key("a"));
        assert_eq!(c.get(&"a".to_string()), Some(2));
        assert_eq!(c.loads, 2);
    }
}
