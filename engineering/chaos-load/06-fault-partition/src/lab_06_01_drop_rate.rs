//! Lab 06-01
pub fn drop_call(rate_pct: u32, roll: u32) -> bool { rate_pct<=100 && roll < rate_pct }
#[cfg(test)] mod tests { use super::*; #[test] fn d(){assert!(drop_call(50,10));} #[test] fn k(){assert!(!drop_call(50,80));} }
