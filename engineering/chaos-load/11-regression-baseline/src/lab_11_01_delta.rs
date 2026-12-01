//! Lab 11-01
pub fn regress(p99: f64, baseline: f64, tol: f64) -> bool { baseline>0.0 && (p99-baseline)/baseline > tol }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(regress(120.0,100.0,0.1));} #[test] fn n(){assert!(!regress(105.0,100.0,0.1));} }
