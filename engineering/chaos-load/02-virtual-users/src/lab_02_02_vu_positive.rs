//! Lab 02-02
pub fn max_ok(max: u32) -> bool { max>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(max_ok(1));} }
