//! Lab 09-02 — rate positive
pub fn rate_ok(rate_e6: i64) -> bool { rate_e6 > 0 }
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(rate_ok(1));} #[test] fn bad(){assert!(!rate_ok(0));} }
