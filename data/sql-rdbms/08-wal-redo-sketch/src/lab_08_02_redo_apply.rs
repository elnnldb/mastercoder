//! Lab 08-02 — Redo apply
//!
//! **WHY:** After crash, redo WAL records to restore committed page images.
//! **WORKED EXAMPLE:** Apply records with lsn >= from_lsn onto a page map.
//! **HARD MODE:** Wipe; rebuild redo_from.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalRecord {
    pub lsn: u64,
    pub page: u32,
    pub value: i64,
}

pub fn redo_from(wal: &[WalRecord], from_lsn: u64, pages: &mut BTreeMap<u32, i64>) {
    for r in wal {
        if r.lsn >= from_lsn {
            pages.insert(r.page, r.value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_from_checkpoint() {
        let wal = vec![
            WalRecord { lsn: 1, page: 1, value: 10 },
            WalRecord { lsn: 2, page: 1, value: 20 },
            WalRecord { lsn: 3, page: 2, value: 30 },
        ];
        let mut pages = BTreeMap::new();
        pages.insert(1, 0); // stale
        redo_from(&wal, 2, &mut pages);
        assert_eq!(pages.get(&1), Some(&20));
        assert_eq!(pages.get(&2), Some(&30));
    }

    #[test]
    fn skips_before_from() {
        let wal = vec![WalRecord { lsn: 1, page: 1, value: 99 }];
        let mut pages = BTreeMap::new();
        redo_from(&wal, 2, &mut pages);
        assert!(pages.is_empty());
    }

    #[test]
    fn last_write_wins() {
        let wal = vec![
            WalRecord { lsn: 5, page: 7, value: 1 },
            WalRecord { lsn: 6, page: 7, value: 2 },
        ];
        let mut pages = BTreeMap::new();
        redo_from(&wal, 5, &mut pages);
        assert_eq!(pages[&7], 2);
    }
}
