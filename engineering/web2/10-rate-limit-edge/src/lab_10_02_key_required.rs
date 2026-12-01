pub fn key_ok(k:&str)->bool{ !k.is_empty() }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(key_ok("ip:1"));} }
