//! Lab 12-01
pub fn allowed(svc: &str, allow: &[&str]) -> bool { allow.iter().any(|a| *a==svc) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(allowed("a",&["a"]));} }
