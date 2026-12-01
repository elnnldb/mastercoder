//! Lab 11-01 — velocity rule
pub fn deny_velocity(count_1h: u32, max: u32) -> bool { count_1h > max }
#[cfg(test)]
mod tests { use super::*; #[test] fn d(){assert!(deny_velocity(10,5));} #[test] fn a(){assert!(!deny_velocity(2,5));} }
