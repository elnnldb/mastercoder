//! Lab 09-02 — Recover from checkpoint
//!
//! **WHY:** Recovery loads durable pages then redoes WAL from checkpoint redo LSN.
//! **WORKED EXAMPLE:** recover(base, wal, checkpoint) → consistent page map.
//! **HARD MODE:** Wipe; rebuild recover.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint {
    pub redo_lsn: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalRecord {
    pub lsn: u64,
    pub page: u32,
    pub value: i64,
}

pub fn recover(
    base: &BTreeMap<u32, i64>,
    wal: &[WalRecord],
    cp: Checkpoint,
) -> BTreeMap<u32, i64> {
    let mut pages = base.clone();
    for r in wal {
        if r.lsn >= cp.redo_lsn {
            pages.insert(r.page, r.value);
        }
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuilds_after_crash() {
        let mut base = BTreeMap::new();
        base.insert(1, 100);
        let wal = vec![
            WalRecord { lsn: 10, page: 1, value: 100 }, // at checkpoint
            WalRecord { lsn: 11, page: 1, value: 200 },
            WalRecord { lsn: 12, page: 2, value: 50 },
        ];
        let pages = recover(&base, &wal, Checkpoint { redo_lsn: 10 });
        assert_eq!(pages[&1], 200);
        assert_eq!(pages[&2], 50);
    }

    #[test]
    fn ignores_pre_checkpoint_wal() {
        let base = BTreeMap::from([(1, 7)]);
        let wal = vec![WalRecord { lsn: 3, page: 1, value: 999 }];
        let pages = recover(&base, &wal, Checkpoint { redo_lsn: 10 });
        assert_eq!(pages[&1], 7);
    }

    #[test]
    fn empty_wal_keeps_base() {
        let base = BTreeMap::from([(3, 1)]);
        let pages = recover(&base, &[], Checkpoint { redo_lsn: 1 });
        assert_eq!(pages, base);
    }
}
