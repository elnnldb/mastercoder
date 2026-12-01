pub fn max_ok(max:u64)->bool{ max>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(max_ok(1));} }
