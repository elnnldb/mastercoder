//! Lab 15-02 — WAL ship mental
//!
//! **WHY:** Continuous WAL shipping + base backup enables PITR to a target LSN.
//! **WORKED EXAMPLE:** restore_pitr(backup, shipped_wal, target_lsn).
//! **HARD MODE:** Wipe; rebuild restore_pitr.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseBackup {
    pub start_lsn: u64,
    pub pages: BTreeMap<u32, i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalRecord {
    pub lsn: u64,
    pub page: u32,
    pub value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitRError {
    TargetBeforeBackup,
}

pub fn restore_pitr(
    backup: &BaseBackup,
    wal: &[WalRecord],
    target_lsn: u64,
) -> Result<BTreeMap<u32, i64>, PitRError> {
    if target_lsn < backup.start_lsn {
        return Err(PitRError::TargetBeforeBackup);
    }
    let mut pages = backup.pages.clone();
    for r in wal {
        if r.lsn >= backup.start_lsn && r.lsn <= target_lsn {
            pages.insert(r.page, r.value);
        }
    }
    Ok(pages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replays_to_target() {
        let backup = BaseBackup {
            start_lsn: 10,
            pages: BTreeMap::from([(1, 0)]),
        };
        let wal = vec![
            WalRecord { lsn: 10, page: 1, value: 1 },
            WalRecord { lsn: 11, page: 1, value: 2 },
            WalRecord { lsn: 12, page: 1, value: 3 },
        ];
        let pages = restore_pitr(&backup, &wal, 11).unwrap();
        assert_eq!(pages[&1], 2);
    }

    #[test]
    fn rejects_target_before_backup() {
        let backup = BaseBackup {
            start_lsn: 10,
            pages: BTreeMap::new(),
        };
        assert_eq!(
            restore_pitr(&backup, &[], 5),
            Err(PitRError::TargetBeforeBackup)
        );
    }

    #[test]
    fn stops_at_target() {
        let backup = BaseBackup {
            start_lsn: 1,
            pages: BTreeMap::new(),
        };
        let wal = vec![
            WalRecord { lsn: 1, page: 2, value: 10 },
            WalRecord { lsn: 2, page: 2, value: 20 },
        ];
        let pages = restore_pitr(&backup, &wal, 1).unwrap();
        assert_eq!(pages[&2], 10);
    }
}
