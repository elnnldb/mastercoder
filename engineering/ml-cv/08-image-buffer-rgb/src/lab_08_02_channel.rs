pub fn chan_ok(c:usize) -> bool { c<3 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(chan_ok(2));} #[test] fn n(){assert!(!chan_ok(3));} }
