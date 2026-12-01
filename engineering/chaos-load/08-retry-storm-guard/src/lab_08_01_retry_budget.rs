//! Lab 08-01
pub fn attempts_ok(attempts: u32, max: u32) -> bool { attempts>=1 && attempts<=max }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(attempts_ok(2,3));} #[test] fn n(){assert!(!attempts_ok(5,3));} }
