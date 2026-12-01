//! Lab 08-02 — nonempty batch
pub fn batch_ok(items: &[i64]) -> bool { !items.is_empty() && items.iter().all(|x| *x>0) }
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(batch_ok(&[1]));} #[test] fn empty(){assert!(!batch_ok(&[]));} }
