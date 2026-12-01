//! Lab 08-01 — Log before data
//!
//! **WHY:** WAL rule: durable log record must precede page mutation.
//! **WORKED EXAMPLE:** Store rejects mutate-before-log; accepts log-then-mutate.
//! **HARD MODE:** Wipe; rebuild apply_change.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalRecord {
    pub lsn: u64,
    pub page: u32,
    pub value: i64,
}

#[derive(Debug, Default)]
pub struct Store {
    pub wal: Vec<WalRecord>,
    pub pages: std::collections::BTreeMap<u32, i64>,
    pub last_lsn: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalError {
    MutateBeforeLog,
}

impl Store {
    /// Correct path: append WAL first, then update page.
    pub fn apply_change(&mut self, page: u32, value: i64) -> Result<u64, WalError> {
        self.last_lsn += 1;
        let lsn = self.last_lsn;
        self.wal.push(WalRecord { lsn, page, value });
        self.pages.insert(page, value);
        Ok(lsn)
    }

    /// Illegal helper used only to demonstrate the invariant check.
    pub fn illegal_mutate_without_log(&mut self, page: u32, value: i64) -> Result<(), WalError> {
        let _ = (page, value);
        Err(WalError::MutateBeforeLog)
    }

    pub fn page(&self, page: u32) -> Option<i64> {
        self.pages.get(&page).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_then_data() {
        let mut s = Store::default();
        let lsn = s.apply_change(1, 42).unwrap();
        assert_eq!(lsn, 1);
        assert_eq!(s.wal.len(), 1);
        assert_eq!(s.page(1), Some(42));
    }

    #[test]
    fn rejects_mutate_before_log() {
        let mut s = Store::default();
        assert_eq!(
            s.illegal_mutate_without_log(1, 9),
            Err(WalError::MutateBeforeLog)
        );
        assert!(s.pages.is_empty());
    }

    #[test]
    fn lsn_monotonic() {
        let mut s = Store::default();
        assert_eq!(s.apply_change(1, 1).unwrap(), 1);
        assert_eq!(s.apply_change(2, 2).unwrap(), 2);
        assert_eq!(s.wal[1].lsn, 2);
    }
}
