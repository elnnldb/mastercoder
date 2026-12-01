pub fn work_ok(w:u64)->bool{ w>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(work_ok(1));} }
