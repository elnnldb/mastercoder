pub fn sid_ok(sid:&str)->bool{ sid.len()>=16 && sid.is_ascii() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(sid_ok("abcdefghijklmnop"));} #[test] fn n(){assert!(!sid_ok("short"));} }
