//! Lab 09-01
pub fn should_open(errors: u32, total: u32, threshold: f64) -> bool { total>0 && (errors as f64 / total as f64) >= threshold }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(should_open(5,10,0.4));} }
