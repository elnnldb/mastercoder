pub fn stipend_ok(s:u64)->bool{ s>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(stipend_ok(1));} }
