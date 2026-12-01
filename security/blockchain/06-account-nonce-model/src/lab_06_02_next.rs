pub fn next_nonce(n:u64)->Option<u64>{ n.checked_add(1) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_eq!(next_nonce(3), Some(4));} }
