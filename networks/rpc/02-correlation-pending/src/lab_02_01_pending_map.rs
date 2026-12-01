//! Lab 02-01 — Pending correlation map
//!
//! **WHY:** Duplicate ids corrupt which waiter gets the result.
//! **HARD MODE:** Wipe; rebuild PendingMap.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct PendingMap {
    inner: HashMap<String, u64>, // id → deadline_ms
}

impl PendingMap {
    pub fn register(&mut self, id: &str, deadline_ms: u64) -> Result<(), &'static str> {
        if id.is_empty() {
            return Err("empty-id");
        }
        if self.inner.contains_key(id) {
            return Err("duplicate-id");
        }
        self.inner.insert(id.into(), deadline_ms);
        Ok(())
    }

    pub fn complete(&mut self, id: &str) -> Result<u64, &'static str> {
        self.inner.remove(id).ok_or("orphan-response")
    }

    pub fn len(&self) -> usize {
        self.inner.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_and_complete() {
        let mut p = PendingMap::default();
        assert!(p.register("a", 1000).is_ok());
        assert_eq!(p.complete("a").unwrap(), 1000);
        assert_eq!(p.len(), 0);
    }

    #[test]
    fn duplicate_and_orphan() {
        let mut p = PendingMap::default();
        p.register("a", 1).unwrap();
        assert_eq!(p.register("a", 2), Err("duplicate-id"));
        assert_eq!(p.complete("missing"), Err("orphan-response"));
    }
}
