//! Lab 03-04 — OnceLock
//!
//! **WHY:** `OnceLock` = thread-safe one-time init. Prefer passing a slot in tests — process-global statics poison later tests. Production: one static is fine.
//!
//! **WORKED EXAMPLE:** See lab 03-04: `get_config(&slot), Some("cfg-a")` must hold when you run `cargo test`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.
use std::sync::OnceLock;

pub fn init_config(slot: &OnceLock<String>, value: String) -> Result<(), String> {
    slot.set(value).map_err(|v| v)
}

pub fn get_config(slot: &OnceLock<String>) -> Option<&str> {
    slot.get().map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_init() {
        let slot = OnceLock::new();
        assert!(init_config(&slot, "cfg-a".into()).is_ok());
        assert_eq!(get_config(&slot), Some("cfg-a"));
        assert!(init_config(&slot, "again".into()).is_err());
        assert_eq!(get_config(&slot), Some("cfg-a"));
    }
}
