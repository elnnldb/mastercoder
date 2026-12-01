//! Lab 05-01 — idempotency key store
//!
//! **WHY:** Retried payment/ledger requests must return the original result
//! when the key and payload match. A reused key with a *different* payload is
//! a conflict, not a silent overwrite.
//! **WORKED EXAMPLE:** First `execute("k1", "pay:10")` → Fresh; replay same →
//! Replay; same key `"pay:11"` → Conflict.
//! **HARD MODE:** Wipe; rebuild `IdemStore::execute`.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdemOutcome {
    Fresh { result: String },
    Replay { result: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdemErr {
    EmptyKey,
    Conflict { key: String },
}

#[derive(Debug, Default, Clone)]
pub struct IdemStore {
    /// key → (payload fingerprint, stored result)
    map: HashMap<String, (String, String)>,
}

impl IdemStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }

    /// Record or replay. `handler` runs only on first sight of the key.
    pub fn execute<F>(
        &mut self,
        key: &str,
        payload: &str,
        handler: F,
    ) -> Result<IdemOutcome, IdemErr>
    where
        F: FnOnce(&str) -> String,
    {
        if key.trim().is_empty() {
            return Err(IdemErr::EmptyKey);
        }
        if let Some((stored_payload, result)) = self.map.get(key) {
            if stored_payload == payload {
                return Ok(IdemOutcome::Replay {
                    result: result.clone(),
                });
            }
            return Err(IdemErr::Conflict {
                key: key.to_string(),
            });
        }
        let result = handler(payload);
        self.map
            .insert(key.to_string(), (payload.to_string(), result.clone()));
        Ok(IdemOutcome::Fresh { result })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_then_replay_same_payload() {
        let mut store = IdemStore::new();
        let a = store
            .execute("k1", "amt=100", |p| format!("ok:{p}"))
            .unwrap();
        assert_eq!(
            a,
            IdemOutcome::Fresh {
                result: "ok:amt=100".into()
            }
        );
        let b = store
            .execute("k1", "amt=100", |_| "should-not-run".into())
            .unwrap();
        assert_eq!(
            b,
            IdemOutcome::Replay {
                result: "ok:amt=100".into()
            }
        );
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn conflict_on_different_payload() {
        let mut store = IdemStore::new();
        store
            .execute("k1", "amt=100", |_| "r1".into())
            .unwrap();
        assert!(matches!(
            store.execute("k1", "amt=200", |_| "r2".into()),
            Err(IdemErr::Conflict { .. })
        ));
    }

    #[test]
    fn empty_key_rejected() {
        let mut store = IdemStore::new();
        assert_eq!(
            store.execute("  ", "x", |_| "y".into()),
            Err(IdemErr::EmptyKey)
        );
    }
}
