//! Lab 12-02 — Dedup window expiry
//!
//! **WHY:** Dedup stores must expire entries or grow forever.
//! **WORKED EXAMPLE:** TTL-based purge by timestamp.
//! **HARD MODE:** Wipe; rebuild.

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct DedupWindow {
    entries: HashMap<String, u64>,
    pub ttl: u64,
}

impl DedupWindow {
    pub fn new(ttl: u64) -> Self {
        Self {
            entries: HashMap::new(),
            ttl,
        }
    }

    pub fn purge(&mut self, now: u64) {
        self.entries.retain(|_, ts| now.saturating_sub(*ts) <= self.ttl);
    }

    pub fn accept(&mut self, message_id: &str, now: u64) -> bool {
        self.purge(now);
        if self.entries.contains_key(message_id) {
            return false;
        }
        self.entries.insert(message_id.to_string(), now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expires_after_ttl() {
        let mut w = DedupWindow::new(10);
        assert!(w.accept("m1", 100));
        assert!(!w.accept("m1", 105));
        assert!(w.accept("m1", 111));
    }
}
