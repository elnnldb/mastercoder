pub fn is_safe(m:&str)->bool{ matches!(m,"GET"|"HEAD"|"OPTIONS") }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(is_safe("GET"));} #[test] fn n(){assert!(!is_safe("POST"));} }
