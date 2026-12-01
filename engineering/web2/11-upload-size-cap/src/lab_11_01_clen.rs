pub fn body_ok(content_length: u64, max: u64) -> bool { content_length <= max }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(body_ok(10,100));} #[test] fn n(){assert!(!body_ok(200,100));} }
