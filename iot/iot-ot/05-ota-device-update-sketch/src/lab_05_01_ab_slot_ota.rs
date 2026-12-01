//! Lab 05-01 — A/B slot OTA
//!
//! **WHY:** A/B slots let devices boot previous firmware if update fails.
//! **WORKED EXAMPLE:** active A; write B; switch; rollback restores A.
//! **HARD MODE:** Wipe; add health gate; teach staged rollout.

use std::collections::HashMap;

pub struct AbOta {
    pub slots: HashMap<String, Option<String>>,
    pub active: String,
}

impl Default for AbOta {
    fn default() -> Self { Self::new() }
}

impl AbOta {
    pub fn new() -> Self {
        Self {
            slots: HashMap::from([("A".into(), Some("1.0.0".into())), ("B".into(), None)]),
            active: "A".into(),
        }
    }
    pub fn write_inactive(&mut self, version: &str) -> String {
        let inactive = if self.active == "A" { "B" } else { "A" };
        self.slots.insert(inactive.to_string(), Some(version.to_string()));
        inactive.to_string()
    }
    pub fn switch(&mut self) {
        self.active = if self.active == "A" { "B".into() } else { "A".into() };
    }
    pub fn rollback(&mut self) { self.switch(); }
    pub fn running(&self) -> Option<&String> {
        self.slots.get(&self.active).and_then(|v| v.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ab() {
        let mut o = AbOta::new();
        assert_eq!(o.write_inactive("1.1.0"), "B");
        o.switch();
        assert_eq!(o.running().map(|s| s.as_str()), Some("1.1.0"));
        o.rollback();
        assert_eq!(o.running().map(|s| s.as_str()), Some("1.0.0"));
    }
}

