pub fn balanced_len(n:usize)->bool{ n>0 && n.is_power_of_two() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(balanced_len(4));} #[test] fn n(){assert!(!balanced_len(3));} }
