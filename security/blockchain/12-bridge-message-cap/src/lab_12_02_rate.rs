pub fn rate_ok(count:u32, max:u32)->bool{ count<=max }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(rate_ok(1,5));} }
