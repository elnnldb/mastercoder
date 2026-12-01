//! Lab 03-01
pub fn bucket(ms: u64, edges: &[u64]) -> Option<usize> { for (i,e) in edges.iter().enumerate() { if ms <= *e { return Some(i); } } None }
#[cfg(test)] mod tests { use super::*; #[test] fn b(){assert_eq!(bucket(30,&[10,50,100]), Some(1));} }
