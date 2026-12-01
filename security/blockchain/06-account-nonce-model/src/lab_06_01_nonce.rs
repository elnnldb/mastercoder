pub fn nonce_ok(account_nonce:u64, tx_nonce:u64)->bool{ tx_nonce==account_nonce }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(nonce_ok(3,3));} #[test] fn n(){assert!(!nonce_ok(3,4));} }
