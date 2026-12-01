pub fn predict(score:f64, thr:f64) -> bool { score >= thr }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(predict(0.6,0.5));} }
