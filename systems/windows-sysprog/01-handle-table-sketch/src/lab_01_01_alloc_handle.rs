pub fn alloc(next:&mut u32)->u32{let h=*next; *next+=1; h}
#[cfg(test)] mod tests { use super::*; #[test] fn a(){let mut n=1; assert_eq!(alloc(&mut n),1); assert_eq!(n,2);} }
