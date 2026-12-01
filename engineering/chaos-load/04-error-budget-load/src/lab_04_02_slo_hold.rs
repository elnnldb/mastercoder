//! Lab 04-02
pub fn holds(burn: f64, max: f64) -> bool { burn <= max }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(holds(0.01,0.05));} }
