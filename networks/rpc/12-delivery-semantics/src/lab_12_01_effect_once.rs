//! Lab 12-01 — Idempotent effect dedupe
//!
//! **WHY:** At-least-once RPC without dedupe doubles charges/writes.
//! **HARD MODE:** Wipe; rebuild EffectLog.

use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct EffectLog {
    seen: HashSet<String>,
}

impl EffectLog {
    pub fn apply_once(&mut self, idem_key: &str) -> Result<bool, &'static str> {
        if idem_key.is_empty() {
            return Err("empty-key");
        }
        if !self.seen.insert(idem_key.into()) {
            return Ok(false); // duplicate — already applied
        }
        Ok(true) // first time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_then_duplicate() {
        let mut log = EffectLog::default();
        assert_eq!(log.apply_once("k1"), Ok(true));
        assert_eq!(log.apply_once("k1"), Ok(false));
        assert_eq!(log.apply_once(""), Err("empty-key"));
    }
}
