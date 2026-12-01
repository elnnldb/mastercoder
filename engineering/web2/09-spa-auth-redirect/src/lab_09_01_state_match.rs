pub fn state_ok(sent:&str, returned:&str)->bool{ !sent.is_empty() && sent==returned }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(state_ok("s","s"));} #[test] fn n(){assert!(!state_ok("s","t"));} }
