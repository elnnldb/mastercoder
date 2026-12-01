pub fn trust_ok(tier: &str) -> bool { matches!(tier, "browser"|"edge"|"origin"|"app"|"db") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(trust_ok("edge"));} #[test] fn n(){assert!(!trust_ok("random"));} }
