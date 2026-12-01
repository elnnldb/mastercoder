//! Lab 08-02
pub fn max_ok(max: u32) -> bool { (1..=10).contains(&max) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(max_ok(3));} #[test] fn n(){assert!(!max_ok(0));} }
