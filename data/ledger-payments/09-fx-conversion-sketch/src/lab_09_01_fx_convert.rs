//! Lab 09-01 — fx convert minor units
pub fn convert(amount: i64, rate_e6: i64) -> Option<i64> {
    amount.checked_mul(rate_e6)?.checked_div(1_000_000)
}
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert_eq!(convert(100,1_500_000), Some(150));} }
