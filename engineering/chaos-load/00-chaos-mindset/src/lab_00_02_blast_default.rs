//! Lab 00-02
pub fn in_scope(target: &str, allow: &[&str]) -> bool { allow.contains(&target) }
#[cfg(test)] mod tests { use super::*; #[test] fn ok(){assert!(in_scope("pay", &["pay"]));} #[test] fn no(){assert!(!in_scope("all", &["pay"]));} }
