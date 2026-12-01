//! Lab 04-01 — Equality lookup
//!
//! **WHY:** B-tree (mental) equality follows keys to a leaf holding row ids.
//! **WORKED EXAMPLE:** Sorted leaf map: lookup key → Option<rowid>.
//! **HARD MODE:** Wipe; rebuild equality_lookup.

#[derive(Debug, Clone)]
pub struct BTreeLeaf {
    /// Sorted (key, rowid) pairs — stand-in for a leaf page.
    pub entries: Vec<(i64, u32)>,
}

impl BTreeLeaf {
    pub fn equality_lookup(&self, key: i64) -> Option<u32> {
        self.entries
            .binary_search_by_key(&key, |(k, _)| *k)
            .ok()
            .map(|i| self.entries[i].1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf() -> BTreeLeaf {
        BTreeLeaf {
            entries: vec![(1, 100), (3, 300), (5, 500), (9, 900)],
        }
    }

    #[test]
    fn finds_present() {
        assert_eq!(leaf().equality_lookup(5), Some(500));
    }

    #[test]
    fn misses_absent() {
        assert_eq!(leaf().equality_lookup(4), None);
    }

    #[test]
    fn first_and_last() {
        let t = leaf();
        assert_eq!(t.equality_lookup(1), Some(100));
        assert_eq!(t.equality_lookup(9), Some(900));
    }
}
