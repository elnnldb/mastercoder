//! Lab 18-01 — LRU cache
//!
//! **Why this matters:** LRU is the textbook eviction policy for CPU caches, CDNs, and in-memory
//! databases — `HashMap` + linked order gives O(1) get/put.
//!
//! **Worked example:** cap=2: use 1, add 3 evicts 2; get 2 returns -1.
//!
//! **Complexity:** get/put `O(1)` average; space `O(capacity)`.
//!
//! **HARD MODE:** After green, delete fn bodies, re-implement blind in 48h.

use std::collections::{HashMap, VecDeque};

pub struct LruCache {
    cap: usize,
    map: HashMap<i32, i32>,
    order: VecDeque<i32>,
}

impl LruCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            cap: capacity,
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn touch(&mut self, key: i32) {
        if let Some(pos) = self.order.iter().position(|&k| k == key) {
            self.order.remove(pos);
        }
        self.order.push_back(key);
    }

    pub fn get(&mut self, key: i32) -> i32 {
        match self.map.get(&key).copied() {
            Some(v) => {
                self.touch(key);
                v
            }
            None => -1,
        }
    }

    pub fn put(&mut self, key: i32, value: i32) {
        if self.cap == 0 {
            return;
        }
        let had = self.map.contains_key(&key);
        self.map.insert(key, value);
        self.touch(key);
        if !had {
            while self.map.len() > self.cap {
                if let Some(evict) = self.order.pop_front() {
                    self.map.remove(&evict);
                } else {
                    break;
                }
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
        c.put(1, 1);
        c.put(2, 2);
        assert_eq!(c.get(1), 1);
        c.put(3, 3); // evicts 2
        assert_eq!(c.get(2), -1);
        c.put(4, 4); // evicts 1
        assert_eq!(c.get(1), -1);
        assert_eq!(c.get(3), 3);
        assert_eq!(c.get(4), 4);
    }
}