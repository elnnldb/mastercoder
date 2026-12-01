//! Lab 15-01 — Base backup
//!
//! **WHY:** A base backup is a consistent file-level snapshot labeled with start LSN.
//! **WORKED EXAMPLE:** BaseBackup { start_lsn, pages copy }.
//! **HARD MODE:** Wipe; rebuild take_base_backup.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseBackup {
    pub start_lsn: u64,
    pub pages: BTreeMap<u32, i64>,
}

pub fn take_base_backup(wal_tip: u64, pages: &BTreeMap<u32, i64>) -> BaseBackup {
    BaseBackup {
        start_lsn: wal_tip,
        pages: pages.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_pages_and_lsn() {
        let pages = BTreeMap::from([(1, 10), (2, 20)]);
        let b = take_base_backup(50, &pages);
        assert_eq!(b.start_lsn, 50);
        assert_eq!(b.pages[&2], 20);
    }

    #[test]
    fn independent_copy() {
        let mut pages = BTreeMap::from([(1, 1)]);
        let b = take_base_backup(1, &pages);
        pages.insert(1, 99);
        assert_eq!(b.pages[&1], 1);
    }

    #[test]
    fn empty_ok() {
        let b = take_base_backup(0, &BTreeMap::new());
        assert!(b.pages.is_empty());
        assert_eq!(b.start_lsn, 0);
    }
}
