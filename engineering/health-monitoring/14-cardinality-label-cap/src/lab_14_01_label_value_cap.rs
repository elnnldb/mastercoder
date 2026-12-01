//! Lab 14-01 — Label value allowlist/cap
//!
//! **WHY:** User ids / unbounded strings as labels explode cardinality.
//! **WORKED EXAMPLE:** Cap distinct values per label name.
//! **HARD MODE:** Wipe; rebuild LabelCap.

use std::collections::{HashMap, HashSet};

#[derive(Debug, Default)]
pub struct LabelCap {
    pub max_values_per_label: usize,
    seen: HashMap<String, HashSet<String>>,
}

impl LabelCap {
    pub fn new(max_values_per_label: usize) -> Self {
        Self {
            max_values_per_label,
            seen: HashMap::new(),
        }
    }

    pub fn admit(&mut self, label: &str, value: &str) -> bool {
        let set = self.seen.entry(label.to_string()).or_default();
        if set.contains(value) {
            return true;
        }
        if set.len() >= self.max_values_per_label {
            return false;
        }
        set.insert(value.to_string());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_until_cap() {
        let mut c = LabelCap::new(2);
        assert!(c.admit("user", "a"));
        assert!(c.admit("user", "b"));
        assert!(!c.admit("user", "c"));
        assert!(c.admit("user", "a")); // repeat ok
    }
}
