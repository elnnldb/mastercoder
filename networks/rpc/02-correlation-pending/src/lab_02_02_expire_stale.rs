//! Lab 02-02 — Expire stale pending RPCs
//!
//! **WHY:** Without expiry, clients hang forever on lost responses.
//! **HARD MODE:** Wipe; rebuild expire_before.

use std::collections::HashMap;

pub fn expire_before(pending: &mut HashMap<String, u64>, now_ms: u64) -> Vec<String> {
    let mut dead = Vec::new();
    pending.retain(|id, dl| {
        if *dl <= now_ms {
            dead.push(id.clone());
            false
        } else {
            true
        }
    });
    dead.sort();
    dead
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expires_only_stale() {
        let mut m = HashMap::from([
            ("a".into(), 100u64),
            ("b".into(), 500u64),
            ("c".into(), 200u64),
        ]);
        let dead = expire_before(&mut m, 200);
        assert_eq!(dead, vec!["a".to_string(), "c".to_string()]);
        assert!(m.contains_key("b"));
        assert_eq!(m.len(), 1);
    }

    #[test]
    fn none_expired() {
        let mut m = HashMap::from([("x".into(), 999u64)]);
        assert!(expire_before(&mut m, 100).is_empty());
    }
}
