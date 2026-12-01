//! Lab 11-02
pub fn tol_ok(t: f64) -> bool { t>0.0 && t<1.0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(tol_ok(0.1));} }
