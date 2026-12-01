//! Lab 04-02 — no negative cash policy
pub fn cash_ok(balance: i64) -> bool { balance >= 0 }
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(cash_ok(0));} #[test] fn bad(){assert!(!cash_ok(-1));} }
