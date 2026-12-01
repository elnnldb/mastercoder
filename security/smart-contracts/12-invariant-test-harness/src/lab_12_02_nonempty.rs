pub fn has_holders(n:usize)->bool{ n>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(has_holders(1));} }
