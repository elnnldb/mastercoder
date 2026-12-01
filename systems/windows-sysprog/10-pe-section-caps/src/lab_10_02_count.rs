pub fn count_ok(n:u16, max:u16)->bool{n>=1 && n<=max}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(count_ok(3,96));} }
