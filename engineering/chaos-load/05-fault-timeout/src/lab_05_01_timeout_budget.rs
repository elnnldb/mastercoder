//! Lab 05-01
pub fn within(wait_ms: u32, budget_ms: u32) -> bool { wait_ms>0 && wait_ms<=budget_ms }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(within(50,100));} #[test] fn n(){assert!(!within(150,100));} }
