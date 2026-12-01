pub fn csrf_ok(session_token:&str, form_token:&str)->bool{ !session_token.is_empty() && session_token==form_token }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(csrf_ok("t","t"));} #[test] fn n(){assert!(!csrf_ok("t","x"));} }
