//! Lab 02-01
pub fn spawn(ok: u32, max: u32) -> bool { ok>0 && ok<=max }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(spawn(10,100));} #[test] fn n(){assert!(!spawn(200,100));} }
