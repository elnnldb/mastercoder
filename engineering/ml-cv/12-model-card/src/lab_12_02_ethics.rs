pub fn data_claim_ok(licensed: bool) -> bool { licensed }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(data_claim_ok(true));} }
