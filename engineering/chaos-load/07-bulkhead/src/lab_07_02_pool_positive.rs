//! Lab 07-02
pub fn cap_ok(c: u32) -> bool { c>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(cap_ok(1));} }
