//! Lab 13-01 — Dual-active key window
//!
//! **WHY:** Rotation needs an overlap window so old ciphertext still verifies.
//! **WORKED EXAMPLE:** Keyring keeps current + previous during window.
//! **HARD MODE:** Wipe; rebuild rotate from Keyring alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyring {
    pub current_id: String,
    pub previous_id: Option<String>,
}

impl Keyring {
    pub fn new(current_id: impl Into<String>) -> Self {
        Self {
            current_id: current_id.into(),
            previous_id: None,
        }
    }

    pub fn rotate(&mut self, new_id: impl Into<String>) {
        self.previous_id = Some(std::mem::replace(&mut self.current_id, new_id.into()));
    }

    pub fn active_ids(&self) -> Vec<&str> {
        let mut ids = vec![self.current_id.as_str()];
        if let Some(p) = &self.previous_id {
            ids.push(p.as_str());
        }
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dual_window_after_rotate() {
        let mut k = Keyring::new("v1");
        k.rotate("v2");
        assert_eq!(k.active_ids(), vec!["v2", "v1"]);
    }
}
