pub fn idx(row:usize,col:usize,w:usize,c:usize) -> Option<usize> { row.checked_mul(w)?.checked_mul(3)?.checked_add(col.checked_mul(3)?)?.checked_add(c) }
#[cfg(test)] mod tests { use super::*; #[test] fn i(){assert_eq!(idx(1,1,2,0), Some(9));} }
