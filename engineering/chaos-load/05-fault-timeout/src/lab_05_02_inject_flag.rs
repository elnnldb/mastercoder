//! Lab 05-02
pub fn inject_ok(lab: bool) -> bool { lab }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(inject_ok(true));} #[test] fn n(){assert!(!inject_ok(false));} }
