//! Lab 06-02
pub fn rate_ok(r: u32) -> bool { r<=100 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(rate_ok(100));} #[test] fn n(){assert!(!rate_ok(101));} }
