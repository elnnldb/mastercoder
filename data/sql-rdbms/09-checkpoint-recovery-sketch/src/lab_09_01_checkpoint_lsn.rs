//! Lab 09-01 — Checkpoint LSN
//!
//! **WHY:** A checkpoint records the LSN from which recovery must redo.
//! **WORKED EXAMPLE:** Checkpoint holds redo_lsn; newer WAL advances tip.
//! **HARD MODE:** Wipe; rebuild Checkpoint::record.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint {
    pub redo_lsn: u64,
    pub taken_at_lsn: u64,
}

impl Checkpoint {
    pub fn record(current_wal_tip: u64) -> Self {
        Self {
            redo_lsn: current_wal_tip,
            taken_at_lsn: current_wal_tip,
        }
    }

    pub fn needs_redo_through(&self, wal_tip: u64) -> bool {
        wal_tip > self.redo_lsn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_tip() {
        let cp = Checkpoint::record(40);
        assert_eq!(cp.redo_lsn, 40);
        assert_eq!(cp.taken_at_lsn, 40);
    }

    #[test]
    fn redo_needed_after_new_wal() {
        let cp = Checkpoint::record(10);
        assert!(cp.needs_redo_through(15));
        assert!(!cp.needs_redo_through(10));
    }

    #[test]
    fn no_redo_at_exact() {
        let cp = Checkpoint::record(5);
        assert!(!cp.needs_redo_through(5));
    }
}
