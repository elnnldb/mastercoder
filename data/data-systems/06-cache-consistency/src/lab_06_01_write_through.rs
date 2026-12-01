//! Lab 06-01 — Write-through cache
//!
//! **WHY:** Write-through keeps cache and store aligned on every write.
//! **WORKED EXAMPLE:** put updates both; get hits cache after write.
//! **HARD MODE:** Wipe; contrast write-behind; name durability tradeoffs.

use std::collections::HashMap;
use std::hash::Hash;

pub struct WriteThrough<K, V> {
    pub store: HashMap<K, V>,
    pub cache: HashMap<K, V>,
}

impl<K: Eq + Hash + Clone, V: Clone> Default for WriteThrough<K, V> {
    fn default() -> Self { Self::new() }
}

impl<K: Eq + Hash + Clone, V: Clone> WriteThrough<K, V> {
    pub fn new() -> Self { Self { store: HashMap::new(), cache: HashMap::new() } }
    pub fn put(&mut self, key: K, value: V) {
        self.store.insert(key.clone(), value.clone());
        self.cache.insert(key, value);
    }
    pub fn get(&mut self, key: &K) -> Option<V> {
        if let Some(v) = self.cache.get(key) {
            return Some(v.clone());
        }
        if let Some(v) = self.store.get(key).cloned() {
            self.cache.insert(key.clone(), v.clone());
            return Some(v);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn write_through() {
        let mut c = WriteThrough::new();
        c.put("a".to_string(), 1);
        assert_eq!(c.store.get("a"), Some(&1));
        assert_eq!(c.cache.get("a"), Some(&1));
        assert_eq!(c.get(&"a".to_string()), Some(1));
    }
}
