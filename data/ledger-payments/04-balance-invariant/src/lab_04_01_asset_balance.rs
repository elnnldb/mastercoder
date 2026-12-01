//! Lab 04-01 — asset balance
pub fn asset_balance(debits: i64, credits: i64) -> i64 { debits - credits }
#[cfg(test)]
mod tests { use super::*; #[test] fn b(){ assert_eq!(asset_balance(10,3),7);} }
