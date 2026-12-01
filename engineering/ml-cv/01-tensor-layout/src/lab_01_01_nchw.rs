pub fn numel(n:usize,c:usize,h:usize,w:usize) -> Option<usize> { n.checked_mul(c)?.checked_mul(h)?.checked_mul(w) }
#[cfg(test)] mod tests { use super::*; #[test] fn n(){assert_eq!(numel(1,3,2,2), Some(12));} }
