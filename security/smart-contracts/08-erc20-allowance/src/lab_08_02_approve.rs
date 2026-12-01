pub fn approve(allowance:&mut u64, amount:u64){ *allowance=amount; }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let mut a=0; approve(&mut a,9); assert_eq!(a,9);} }
