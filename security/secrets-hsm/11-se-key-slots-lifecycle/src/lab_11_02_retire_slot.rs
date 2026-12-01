//! Lab 11-02 — Retire slot
//!
//! **WHY:** Retiring ends use without leaving extractable material in Active.
//! **WORKED EXAMPLE:** Active→Retired; use_key fails after retire.
//! **HARD MODE:** Wipe; rebuild retire transition from SlotState alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotState {
    Empty,
    Active,
    Retired,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySlot {
    pub id: u32,
    pub state: SlotState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlotError {
    NotActive,
    AlreadyRetired,
}

impl KeySlot {
    pub fn retire(&mut self) -> Result<(), SlotError> {
        match self.state {
            SlotState::Active => {
                self.state = SlotState::Retired;
                Ok(())
            }
            SlotState::Retired => Err(SlotError::AlreadyRetired),
            SlotState::Empty => Err(SlotError::NotActive),
        }
    }

    pub fn usable(&self) -> bool {
        self.state == SlotState::Active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retire_blocks_use() {
        let mut s = KeySlot {
            id: 1,
            state: SlotState::Active,
        };
        assert!(s.usable());
        s.retire().unwrap();
        assert!(!s.usable());
        assert_eq!(s.retire(), Err(SlotError::AlreadyRetired));
    }
}
