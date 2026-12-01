pub fn need_ok(n:u32)->bool{ n>0 && n<=32 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(need_ok(8));} }
