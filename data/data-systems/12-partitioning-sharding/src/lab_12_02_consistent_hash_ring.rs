//! Lab 12-02 — Consistent hash ring
//!
//! **WHY:** Consistent hashing moves only a slice of keys when nodes join/leave.
//! **WORKED EXAMPLE:** add nodes; key owner stable until ring changes near it.
//! **HARD MODE:** Wipe; add virtual nodes; teach load balance.

use std::collections::BTreeMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn h(s: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish()
}

pub struct HashRing {
    ring: BTreeMap<u64, String>,
}

impl Default for HashRing {
    fn default() -> Self { Self::new() }
}

impl HashRing {
    pub fn new() -> Self { Self { ring: BTreeMap::new() } }
    pub fn add_node(&mut self, node: &str) {
        self.ring.insert(h(node), node.to_string());
    }
    pub fn remove_node(&mut self, node: &str) {
        self.ring.remove(&h(node));
    }
    pub fn owner(&self, key: &str) -> String {
        assert!(!self.ring.is_empty(), "empty ring");
        let hk = h(key);
        for (point, node) in &self.ring {
            if hk <= *point {
                return node.clone();
            }
        }
        self.ring.values().next().unwrap().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ring() {
        let mut r = HashRing::new();
        r.add_node("n1");
        r.add_node("n2");
        let o1 = r.owner("key-a");
        assert!(o1 == "n1" || o1 == "n2");
        r.add_node("n3");
        let o2 = r.owner("key-a");
        assert!(["n1", "n2", "n3"].contains(&o2.as_str()));
    }
}

