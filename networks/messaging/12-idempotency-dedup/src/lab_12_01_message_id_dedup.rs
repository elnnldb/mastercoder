//! Lab 12-01 — message-id dedup window
//!
//! **WHY:** Exactly-once sketches reject duplicate message ids inside a window.
//! **WORKED EXAMPLE:** Insert-or-reject set.
//! **HARD MODE:** Wipe; rebuild.

use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct DedupSet {
    seen: HashSet<String>,
}

impl DedupSet {
    pub fn accept(&mut self, message_id: &str) -> bool {
        self.seen.insert(message_id.to_string())
    }

    pub fn len(&self) -> usize {
        self.seen.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_ok_second_dup() {
        let mut d = DedupSet::default();
        assert!(d.accept("m1"));
        assert!(!d.accept("m1"));
        assert!(d.accept("m2"));
        assert_eq!(d.len(), 2);
    }
}
