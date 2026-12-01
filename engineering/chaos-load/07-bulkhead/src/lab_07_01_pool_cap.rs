//! Lab 07-01
pub fn admit(active: u32, cap: u32) -> bool { active < cap }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(admit(3,4));} #[test] fn n(){assert!(!admit(4,4));} }
