//! Lab 03-01 — Contract storage slot map
//!
//! **WHY:** EVM storage is a sparse 2^256 key-value map. Unset slots read as 0.
//! Labs bound the façade map and track dirty slots for audits.
//! **WORKED EXAMPLE:** `set(1,9); get(1)==9; get(2)==0`.
//! **HARD MODE:** Wipe; rebuild Storage with bounds + dirty set.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlotErr {
    SlotOutOfBounds { slot: u64, max: u64 },
    ValueOverflow,
}

#[derive(Debug, Clone)]
pub struct Storage {
    map: BTreeMap<u64, u64>,
    dirty: BTreeSet<u64>,
    max_slot: u64,
}

impl Storage {
    pub fn new(max_slot: u64) -> Self {
        Self {
            map: BTreeMap::new(),
            dirty: BTreeSet::new(),
            max_slot,
        }
    }

    fn check_slot(&self, slot: u64) -> Result<(), SlotErr> {
        if slot > self.max_slot {
            return Err(SlotErr::SlotOutOfBounds {
                slot,
                max: self.max_slot,
            });
        }
        Ok(())
    }

    pub fn get(&self, slot: u64) -> Result<u64, SlotErr> {
        self.check_slot(slot)?;
        Ok(*self.map.get(&slot).unwrap_or(&0))
    }

    pub fn set(&mut self, slot: u64, value: u64) -> Result<(), SlotErr> {
        self.check_slot(slot)?;
        if value == 0 {
            self.map.remove(&slot);
        } else {
            self.map.insert(slot, value);
        }
        self.dirty.insert(slot);
        Ok(())
    }

    pub fn dirty_slots(&self) -> Vec<u64> {
        self.dirty.iter().copied().collect()
    }

    pub fn occupied(&self) -> usize {
        self.map.len()
    }
}

/// Compatibility helpers using an unbounded HashMap-like API via Storage.
pub fn get(store: &Storage, slot: u64) -> u64 {
    store.get(slot).unwrap_or(0)
}

pub fn set(store: &mut Storage, slot: u64, v: u64) {
    let _ = store.set(slot, v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_set_zero_default() {
        let mut s = Storage::new(100);
        set(&mut s, 1, 9);
        assert_eq!(get(&s, 1), 9);
        assert_eq!(get(&s, 2), 0);
        s.set(1, 0).unwrap();
        assert_eq!(s.get(1).unwrap(), 0);
        assert_eq!(s.occupied(), 0);
        assert!(s.dirty_slots().contains(&1));
    }

    #[test]
    fn rejects_oob_slot() {
        let mut s = Storage::new(10);
        assert!(matches!(
            s.set(11, 1),
            Err(SlotErr::SlotOutOfBounds { slot: 11, .. })
        ));
        assert!(matches!(
            s.get(99),
            Err(SlotErr::SlotOutOfBounds { .. })
        ));
    }
}
