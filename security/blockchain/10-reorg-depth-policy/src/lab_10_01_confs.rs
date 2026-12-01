pub fn confirmed(depth:u64, need:u64)->bool{ depth>=need && need>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(confirmed(6,6));} #[test] fn n(){assert!(!confirmed(2,6));} }
