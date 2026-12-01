//! Lab 10-02 — break material
pub fn material(diff: i64, threshold: i64) -> bool { diff.abs() >= threshold }
#[cfg(test)]
mod tests { use super::*; #[test] fn yes(){assert!(material(5,5));} #[test] fn no(){assert!(!material(1,5));} }
