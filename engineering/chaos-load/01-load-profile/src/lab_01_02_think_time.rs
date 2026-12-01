//! Lab 01-02
pub fn think_ok(ms: i64) -> bool { ms>=0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(think_ok(0));} #[test] fn n(){assert!(!think_ok(-1));} }
