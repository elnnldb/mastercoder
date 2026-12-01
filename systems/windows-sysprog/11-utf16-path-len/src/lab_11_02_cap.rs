pub fn cap_ok(n: u32) -> bool { n > 0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(cap_ok(1));} #[test] fn n(){assert!(!cap_ok(0));} }
