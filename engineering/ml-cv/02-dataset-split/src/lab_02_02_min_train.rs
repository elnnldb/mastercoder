pub fn train_majority(train:f64) -> bool { train >= 0.5 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(train_majority(0.7));} }
