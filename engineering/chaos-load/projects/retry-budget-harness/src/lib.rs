//! Capstone retry budget
pub fn ok(attempts:u32,max:u32)->bool{(1..=max).contains(&attempts)}
#[cfg(test)] mod tests{use super::*; #[test] fn y(){assert!(ok(2,3));} #[test] fn n(){assert!(!ok(4,3));}}
