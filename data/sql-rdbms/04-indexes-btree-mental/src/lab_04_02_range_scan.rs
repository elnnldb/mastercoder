//! Lab 04-02 — Range scan
//!
//! **WHY:** Range predicates walk ordered leaves between low and high keys.
//! **WORKED EXAMPLE:** Inclusive [lo, hi] scan over sorted leaf entries.
//! **HARD MODE:** Wipe; rebuild range_scan.

#[derive(Debug, Clone)]
pub struct BTreeLeaf {
    pub entries: Vec<(i64, u32)>,
}

impl BTreeLeaf {
    pub fn range_scan(&self, lo: i64, hi: i64) -> Vec<u32> {
        self.entries
            .iter()
            .filter(|(k, _)| *k >= lo && *k <= hi)
            .map(|(_, id)| *id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leaf() -> BTreeLeaf {
        BTreeLeaf {
            entries: vec![(1, 10), (2, 20), (4, 40), (7, 70), (8, 80)],
        }
    }

    #[test]
    fn inclusive_range() {
        assert_eq!(leaf().range_scan(2, 7), vec![20, 40, 70]);
    }

    #[test]
    fn empty_when_gap() {
        assert!(leaf().range_scan(5, 6).is_empty());
    }

    #[test]
    fn single_key_range() {
        assert_eq!(leaf().range_scan(4, 4), vec![40]);
    }
}
