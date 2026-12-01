//! Lab 08-01 — batch sum
pub fn batch_matches(items: &[i64], total: i64) -> bool { items.iter().sum::<i64>() == total }
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(batch_matches(&[10,20],30));} }
