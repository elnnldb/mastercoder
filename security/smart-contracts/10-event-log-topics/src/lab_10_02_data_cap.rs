pub fn data_ok(n:usize,max:usize)->bool{ n<=max }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(data_ok(8,32));} }
