//! Lab 12-01 — Hash partitioning
//!
//! **WHY:** Hash keys to shards for even load — resharding is the pain.
//! **WORKED EXAMPLE:** key maps stably to shard index.
//! **HARD MODE:** Wipe; show hot keys; teach composite partition keys.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

pub fn shard_for(key: &str, n_shards: usize) -> usize {
    assert!(n_shards >= 1, "n_shards");
    let mut h = DefaultHasher::new();
    key.hash(&mut h);
    (h.finish() as usize) % n_shards
}

pub struct HashPartitioner {
    pub n_shards: usize,
    pub shards: Vec<HashMap<String, String>>,
}

impl HashPartitioner {
    pub fn new(n_shards: usize) -> Self {
        Self { n_shards, shards: (0..n_shards).map(|_| HashMap::new()).collect() }
    }
    pub fn put(&mut self, key: &str, value: &str) -> usize {
        let i = shard_for(key, self.n_shards);
        self.shards[i].insert(key.to_string(), value.to_string());
        i
    }
    pub fn get(&self, key: &str) -> Option<&String> {
        let i = shard_for(key, self.n_shards);
        self.shards[i].get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_partition() {
        let mut p = HashPartitioner::new(4);
        let i = p.put("user:1", "a");
        assert!(i < 4);
        assert_eq!(p.get("user:1").map(|s| s.as_str()), Some("a"));
        assert_eq!(shard_for("user:1", 4), i);
    }
}

