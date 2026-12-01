//! Lab 03-02 — Stateful connection table
//!
//! **WHY:** Lookup existing flows; insert NEW; allow ESTABLISHED.
//! **WORKED EXAMPLE:** Tiny table (Vec) of flow keys.
//! **HARD MODE:** Wipe; rebuild `StateTable` ops.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_03_01_conntrack_states::ConnState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowKey {
    pub src: String,
    pub dst: String,
    pub sport: u16,
    pub dport: u16,
    pub proto: u8,
}

#[derive(Debug, Default)]
pub struct StateTable {
    entries: Vec<(FlowKey, ConnState)>,
}

impl StateTable {
    pub fn lookup(&self, key: &FlowKey) -> Option<ConnState> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, s)| *s)
    }

    pub fn insert(&mut self, key: FlowKey, state: ConnState) {
        if let Some((_, s)) = self.entries.iter_mut().find(|(k, _)| k == &key) {
            *s = state;
        } else {
            self.entries.push((key, state));
        }
    }

    /// Allow if Established/Related/New; insert New for unseen SYN-like keys.
    pub fn admit_new_or_allow(&mut self, key: FlowKey, is_syn: bool) -> bool {
        match self.lookup(&key) {
            Some(ConnState::Established) | Some(ConnState::Related) | Some(ConnState::New) => true,
            Some(ConnState::Invalid) => false,
            None if is_syn => {
                self.insert(key, ConnState::New);
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> FlowKey {
        FlowKey {
            src: "10.0.0.1".into(),
            dst: "10.0.0.2".into(),
            sport: 40000,
            dport: 443,
            proto: 6,
        }
    }

    #[test]
    fn syn_creates_new() {
        let mut t = StateTable::default();
        assert!(t.admit_new_or_allow(key(), true));
        assert_eq!(t.lookup(&key()), Some(ConnState::New));
    }

    #[test]
    fn established_allows() {
        let mut t = StateTable::default();
        t.insert(key(), ConnState::Established);
        assert!(t.admit_new_or_allow(key(), false));
    }

    #[test]
    fn unseen_non_syn_denied() {
        let mut t = StateTable::default();
        assert!(!t.admit_new_or_allow(key(), false));
    }
}
