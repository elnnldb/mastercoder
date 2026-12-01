//! Log-before-data WAL redo from checkpoint LSN.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalRec { pub lsn: u64, pub page: u32, pub value: u32 }

#[derive(Debug, Default)]
pub struct Store {
    pub wal: Vec<WalRec>,
    pub pages: BTreeMap<u32, u32>,
    pub checkpoint_lsn: u64,
    pub next_lsn: u64,
}

impl Store {
    pub fn mutate(&mut self, page: u32, value: u32) -> Result<u64, &'static str> {
        let lsn = self.next_lsn;
        self.next_lsn = self.next_lsn.saturating_add(1);
        self.wal.push(WalRec { lsn, page, value }); // log-before-data
        self.pages.insert(page, value);
        Ok(lsn)
    }

    pub fn checkpoint(&mut self) {
        self.checkpoint_lsn = self.next_lsn.saturating_sub(1);
    }

    /// Crash: drop pages then redo WAL from checkpoint.
    pub fn crash_and_redo(&mut self) {
        self.pages.clear();
        for r in &self.wal {
            if r.lsn >= self.checkpoint_lsn {
                // apply all from checkpoint inclusive for toy
                // actually redo after checkpoint
            }
        }
        for r in self.wal.iter().filter(|r| r.lsn > self.checkpoint_lsn) {
            self.pages.insert(r.page, r.value);
        }
        // also need pages as of checkpoint: rebuild from wal ≤ checkpoint
        let mut base = BTreeMap::new();
        for r in self.wal.iter().filter(|r| r.lsn <= self.checkpoint_lsn) {
            base.insert(r.page, r.value);
        }
        for (p, v) in base {
            self.pages.entry(p).or_insert(v);
        }
        // redo after checkpoint overwrites
        for r in self.wal.iter().filter(|r| r.lsn > self.checkpoint_lsn) {
            self.pages.insert(r.page, r.value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redo_restores_after_crash() {
        let mut s = Store::default();
        s.mutate(1, 10).unwrap();
        s.mutate(2, 20).unwrap();
        s.checkpoint();
        s.mutate(1, 11).unwrap();
        s.crash_and_redo();
        assert_eq!(s.pages.get(&1), Some(&11));
        assert_eq!(s.pages.get(&2), Some(&20));
    }

    #[test]
    fn log_before_data_order() {
        let mut s = Store::default();
        s.mutate(3, 1).unwrap();
        assert_eq!(s.wal[0].page, 3);
        assert!(s.pages.contains_key(&3));
    }
}
