pub fn supply_invariant(balances:&[u64], total:u64)->bool{ balances.iter().sum::<u64>()==total }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(supply_invariant(&[1,2,3],6));} #[test] fn n(){assert!(!supply_invariant(&[1,2],6));} }
