//! Lab 11-01 — Version table
//!
//! **WHY:** schema_migrations records applied versions as a durable ledger.
//! **WORKED EXAMPLE:** Insert versions; query current max.
//! **HARD MODE:** Wipe; rebuild VersionTable.

use std::collections::BTreeSet;

#[derive(Debug, Default)]
pub struct VersionTable {
    applied: BTreeSet<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerError {
    Duplicate,
}

impl VersionTable {
    pub fn record(&mut self, version: u32) -> Result<(), VerError> {
        if !self.applied.insert(version) {
            return Err(VerError::Duplicate);
        }
        Ok(())
    }

    pub fn current(&self) -> Option<u32> {
        self.applied.iter().next_back().copied()
    }

    pub fn contains(&self, version: u32) -> bool {
        self.applied.contains(&version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_current() {
        let mut t = VersionTable::default();
        t.record(1).unwrap();
        t.record(2).unwrap();
        assert_eq!(t.current(), Some(2));
        assert!(t.contains(1));
    }

    #[test]
    fn duplicate_rejected() {
        let mut t = VersionTable::default();
        t.record(1).unwrap();
        assert_eq!(t.record(1), Err(VerError::Duplicate));
    }

    #[test]
    fn empty_current() {
        assert_eq!(VersionTable::default().current(), None);
    }
}
