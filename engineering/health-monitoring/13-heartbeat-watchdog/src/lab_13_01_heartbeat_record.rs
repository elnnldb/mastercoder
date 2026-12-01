//! Lab 13-01 — Heartbeat record
//!
//! **WHY:** Watchdogs need last-seen timestamps per component.
//! **WORKED EXAMPLE:** HeartbeatStore records beats.
//! **HARD MODE:** Wipe; rebuild store.

use std::collections::HashMap;

#[derive(Debug, Default, Clone)]
pub struct HeartbeatStore {
    last_beat: HashMap<String, u64>,
}

impl HeartbeatStore {
    pub fn beat(&mut self, component: &str, now_secs: u64) {
        self.last_beat.insert(component.to_string(), now_secs);
    }

    pub fn last(&self, component: &str) -> Option<u64> {
        self.last_beat.get(component).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_beat() {
        let mut s = HeartbeatStore::default();
        s.beat("worker", 100);
        assert_eq!(s.last("worker"), Some(100));
        assert_eq!(s.last("missing"), None);
    }
}
