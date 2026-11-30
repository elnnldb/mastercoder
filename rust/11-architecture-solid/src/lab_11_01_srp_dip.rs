//! Lab 11-01 — SRP + DIP
//!
//! # Learn the hard way
//!
//! Depend on traits (ports), not concrete IO. Domain services stay testable
//! with in-memory adapters. God modules die here.

use std::collections::HashMap;

pub trait ScanStore {
    fn get(&self, id: u64) -> Option<String>;
}

pub struct MemoryStore {
    pub data: HashMap<u64, String>,
}

impl ScanStore for MemoryStore {
    fn get(&self, id: u64) -> Option<String> {
        self.data.get(&id).cloned()
    }
}

pub struct ArchiveService<S: ScanStore> {
    pub store: S,
}

impl<S: ScanStore> ArchiveService<S> {
    pub fn archive(&self, id: u64) -> Result<String, &'static str> {
        self.store.get(id).ok_or("not found")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archives() {
        let mut data = HashMap::new();
        data.insert(1, "scan-1".into());
        let svc = ArchiveService {
            store: MemoryStore { data },
        };
        assert_eq!(svc.archive(1).unwrap(), "scan-1");
        assert!(svc.archive(9).is_err());
    }
}
