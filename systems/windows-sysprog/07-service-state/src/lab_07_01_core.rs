pub fn ok(v: bool) -> bool { v }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(ok(true));} #[test] fn n(){assert!(!ok(false));} }
