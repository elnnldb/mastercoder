//! Lab 11-02 — amount rule
pub fn deny_amount(amount: i64, max: i64) -> bool { amount > max }
#[cfg(test)]
mod tests { use super::*; #[test] fn d(){assert!(deny_amount(1000,500));} }
