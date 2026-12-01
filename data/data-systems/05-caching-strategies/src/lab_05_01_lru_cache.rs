//! Lab 05-01 — LRU cache
//!
//! **WHY:** Hot keys stay; cold keys evacuate. Capacity without policy is a leak.
//! **WORKED EXAMPLE:** cap 2: a,b,c → a evicted; get(b) refreshes.
//! **HARD MODE:** Wipe; implement with linked hash map; teach O(1) move-to-end.

use std::collections::HashMap;
use std::hash::Hash;

pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, V>,
    order: Vec<K>,
}

impl<K: Eq + Hash + Clone, V: Clone> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self {
        Self { capacity, map: HashMap::new(), order: Vec::new() }
    }
    fn touch(&mut self, key: &K) {
        self.order.retain(|k| k != key);
        self.order.push(key.clone());
    }
    pub fn get(&mut self, key: &K) -> Option<V> {
        if !self.map.contains_key(key) {
            return None;
        }
        self.touch(key);
        self.map.get(key).cloned()
    }
    pub fn put(&mut self, key: K, value: V) {
        if self.map.contains_key(&key) {
            self.touch(&key);
        } else {
            self.order.push(key.clone());
        }
        self.map.insert(key, value);
        while self.map.len() > self.capacity {
            if let Some(old) = self.order.first().cloned() {
                self.order.remove(0);
                self.map.remove(&old);
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lru() {
        let mut c = LruCache::new(2);
        c.put("a".to_string(), 1);
        c.put("b".to_string(), 2);
        c.put("c".to_string(), 3);
        assert!(c.get(&"a".to_string()).is_none());
        assert_eq!(c.get(&"b".to_string()), Some(2));
        c.put("d".to_string(), 4);
        assert!(c.get(&"c".to_string()).is_none());
        assert_eq!(c.get(&"b".to_string()), Some(2));
    }
}
