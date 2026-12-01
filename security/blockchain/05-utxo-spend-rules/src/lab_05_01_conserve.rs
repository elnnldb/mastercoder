pub fn conserve(inputs:u64, outputs:u64, fee:u64)->bool{ inputs==outputs.saturating_add(fee) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(conserve(10,8,2));} #[test] fn n(){assert!(!conserve(10,9,2));} }
