//! Lab 05-02 — key format
pub fn key_ok(k: &str) -> bool { k.len()>=8 && k.is_ascii() }
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(key_ok("abcd1234"));} #[test] fn short(){assert!(!key_ok("a"));} }
