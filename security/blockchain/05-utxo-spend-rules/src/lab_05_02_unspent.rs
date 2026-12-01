pub fn spendable(spent:bool)->bool{ !spent }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(spendable(false));} }
