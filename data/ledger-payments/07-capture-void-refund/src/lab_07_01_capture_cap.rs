//! Lab 07-01 — capture cap
pub fn capture_ok(auth: i64, capture: i64) -> bool { capture > 0 && capture <= auth }
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(capture_ok(100,80));} #[test] fn over(){assert!(!capture_ok(100,120));} }
