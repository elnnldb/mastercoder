//! Lab 10-01
pub fn soak_ok(secs: u64, min_secs: u64) -> bool { secs>=min_secs }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(soak_ok(3600,3600));} }
