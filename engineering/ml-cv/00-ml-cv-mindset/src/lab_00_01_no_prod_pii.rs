pub fn dataset_ok(has_pii: bool, licensed: bool) -> bool { !has_pii && licensed }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(dataset_ok(false,true));} #[test] fn n(){assert!(!dataset_ok(true,true));} }
