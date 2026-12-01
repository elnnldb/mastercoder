pub fn need_ok(n:u64)->bool{ n>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(need_ok(1));} }
