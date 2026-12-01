pub fn is_idempotent(m:&str)->bool{ matches!(m,"GET"|"HEAD"|"PUT"|"DELETE"|"OPTIONS") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(is_idempotent("PUT"));} #[test] fn n(){assert!(!is_idempotent("POST"));} }
