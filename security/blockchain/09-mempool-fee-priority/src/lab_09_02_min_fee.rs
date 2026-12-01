pub fn accept_fee(fee:u64, min:u64)->bool{ fee>=min }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(accept_fee(2,1));} }
