pub fn msg_ok(len:usize, max:usize)->bool{ len>0 && len<=max }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(msg_ok(10,100));} #[test] fn n(){assert!(!msg_ok(200,100));} }
