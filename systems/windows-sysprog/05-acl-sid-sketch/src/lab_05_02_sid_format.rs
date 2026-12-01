pub fn sid_ok(s:&str)->bool{s.starts_with("S-1-")}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(sid_ok("S-1-5-18"));} }
