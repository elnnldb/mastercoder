pub fn batch_ok(n:usize) -> bool { n>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(batch_ok(1));} }
