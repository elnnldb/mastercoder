//! Lab 11-01 — Generate / use slot states
//!
//! **WHY:** SE keys live in slots with explicit lifecycle states.
//! **WORKED EXAMPLE:** generate Empty→Active; use only when Active.
//! **HARD MODE:** Wipe; rebuild SlotState transitions alone.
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
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlotError {
    NotEmpty,
    NotActive,
}

impl KeySlot {
    pub fn empty(id: u32) -> Self {
        Self {
            id,
            state: SlotState::Empty,
            label: String::new(),
        }
    }

    pub fn generate(&mut self, label: &str) -> Result<(), SlotError> {
        if self.state != SlotState::Empty {
            return Err(SlotError::NotEmpty);
        }
        self.label = label.into();
        self.state = SlotState::Active;
        Ok(())
    }

    pub fn use_key(&self) -> Result<&str, SlotError> {
        if self.state != SlotState::Active {
            return Err(SlotError::NotActive);
        }
        Ok(&self.label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_then_use() {
        let mut s = KeySlot::empty(1);
        s.generate("slot-a").unwrap();
        assert_eq!(s.use_key().unwrap(), "slot-a");
    }

    #[test]
    fn cannot_use_empty() {
        let s = KeySlot::empty(1);
        assert_eq!(s.use_key(), Err(SlotError::NotActive));
    }
}
