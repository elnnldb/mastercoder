pub fn conserved(balances:&[u64], total:u64)->bool{ balances.iter().sum::<u64>()==total }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(conserved(&[2,3],5));} #[test] fn n(){assert!(!conserved(&[2,2],5));} }
