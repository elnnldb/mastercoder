pub fn conserved(before:u64, after:u64)->bool{ before==after }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(conserved(10,10));} }
