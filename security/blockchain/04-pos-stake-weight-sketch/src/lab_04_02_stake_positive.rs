pub fn stake_ok(s:u64)->bool{ s>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(stake_ok(1));} }
