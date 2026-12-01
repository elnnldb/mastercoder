use std::collections::HashSet;
pub fn close(open:&mut HashSet<u32>, h:u32)->bool{open.remove(&h)}
#[cfg(test)] mod tests { use super::*; #[test] fn c(){let mut s=HashSet::from([1u32,2]); assert!(close(&mut s,1)); assert!(!close(&mut s,1));} }
