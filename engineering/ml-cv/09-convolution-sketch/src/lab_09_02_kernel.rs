pub fn k_ok(k:&[f64]) -> bool { !k.is_empty() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(k_ok(&[1.0]));} }
