//! Lab 03-02
pub fn p99_index(n: usize) -> Option<usize> { if n==0 {None} else { Some((n*99)/100) } }
#[cfg(test)] mod tests { use super::*; #[test] fn i(){assert_eq!(p99_index(100), Some(99));} }
