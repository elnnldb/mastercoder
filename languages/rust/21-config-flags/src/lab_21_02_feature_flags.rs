//! Lab 21-02 — Feature flags
//!
//! # Learn the hard way
//!
//! Risky paths need a kill switch. Defaults must be safe (usually off).
//! Overrides are explicit; unknown flags fall back to the call-site default.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
pub struct FlagStore {
    overrides: Arc<Mutex<HashMap<String, bool>>>,
}

impl FlagStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&self, name: &str, enabled: bool) {
        self.overrides
            .lock()
            .expect("flag lock")
            .insert(name.to_string(), enabled);
    }

    pub fn clear(&self, name: &str) {
        self.overrides.lock().expect("flag lock").remove(name);
    }

    /// Override wins; otherwise `default`.
    pub fn is_enabled(&self, name: &str, default: bool) -> bool {
        self.overrides
            .lock()
            .expect("flag lock")
            .get(name)
            .copied()
            .unwrap_or(default)
    }

    /// Run `on_enabled` only when the flag is on (after default/override).
    pub fn when_enabled<R>(
        &self,
        name: &str,
        default: bool,
        on_enabled: impl FnOnce() -> R,
    ) -> Option<R> {
        if self.is_enabled(name, default) {
            Some(on_enabled())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_override() {
        let flags = FlagStore::new();
        assert!(!flags.is_enabled("new_checkout", false));
        assert!(flags.is_enabled("legacy_path", true));
        flags.set("new_checkout", true);
        assert!(flags.is_enabled("new_checkout", false));
        flags.clear("new_checkout");
        assert!(!flags.is_enabled("new_checkout", false));
    }

    #[test]
    fn when_enabled_gates() {
        let flags = FlagStore::new();
        assert_eq!(flags.when_enabled("x", false, || 1), None);
        flags.set("x", true);
        assert_eq!(flags.when_enabled("x", false, || 1), Some(1));
    }
}
