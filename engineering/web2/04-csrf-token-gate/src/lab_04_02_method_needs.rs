pub fn needs_csrf(method:&str)->bool{ matches!(method, "POST"|"PUT"|"PATCH"|"DELETE") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(needs_csrf("POST"));} #[test] fn n(){assert!(!needs_csrf("GET"));} }
