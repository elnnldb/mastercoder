//! Lab 12-02
pub fn deny_wildcard(scope: &str) -> bool { scope!="*" && scope!="all" }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(deny_wildcard("pay"));} #[test] fn n(){assert!(!deny_wildcard("*"));} }
