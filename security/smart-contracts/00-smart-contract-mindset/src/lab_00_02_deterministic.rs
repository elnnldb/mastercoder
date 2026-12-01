pub fn same_input_same_out(a:u64,b:u64)->bool{ a==b }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(same_input_same_out(1,1));} }
