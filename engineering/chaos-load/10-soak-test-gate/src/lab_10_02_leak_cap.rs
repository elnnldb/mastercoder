//! Lab 10-02
pub fn errors_ok(err: u64, cap: u64) -> bool { err<=cap }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(errors_ok(1,10));} }
