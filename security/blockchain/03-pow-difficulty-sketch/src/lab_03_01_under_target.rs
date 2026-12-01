pub fn meets_target(hash_leading_zeros:u32, need:u32)->bool{ hash_leading_zeros >= need }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(meets_target(5,4));} #[test] fn n(){assert!(!meets_target(2,4));} }
