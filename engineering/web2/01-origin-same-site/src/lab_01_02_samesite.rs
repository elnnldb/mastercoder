pub fn samesite_ok(v:&str)->bool{matches!(v,"Strict"|"Lax"|"None")}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(samesite_ok("Lax"));} #[test] fn n(){assert!(!samesite_ok("Weird"));} }
