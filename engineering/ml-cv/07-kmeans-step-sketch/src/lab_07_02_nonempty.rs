pub fn ok(cents:&[f64]) -> bool { !cents.is_empty() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(ok(&[1.0]));} }
