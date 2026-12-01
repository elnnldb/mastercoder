pub fn only_owner(sender:&str, owner:&str)->bool{ sender==owner }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(only_owner("0xa","0xa"));} #[test] fn n(){assert!(!only_owner("0xb","0xa"));} }
