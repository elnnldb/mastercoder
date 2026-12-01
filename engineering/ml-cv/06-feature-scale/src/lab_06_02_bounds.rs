pub fn in_unit(v:f64) -> bool { (0.0..=1.0).contains(&v) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(in_unit(0.2));} }
