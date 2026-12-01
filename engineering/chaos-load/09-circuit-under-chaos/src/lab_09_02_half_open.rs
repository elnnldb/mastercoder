//! Lab 09-02
pub fn probe_ok(in_flight: u32) -> bool { in_flight==0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(probe_ok(0));} #[test] fn n(){assert!(!probe_ok(1));} }
