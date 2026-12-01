use std::collections::HashMap;
pub fn get(store:&HashMap<u64,u64>, slot:u64)->u64{ *store.get(&slot).unwrap_or(&0) }
pub fn set(store:&mut HashMap<u64,u64>, slot:u64, v:u64){ store.insert(slot,v); }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){ let mut m=HashMap::new(); set(&mut m,1,9); assert_eq!(get(&m,1),9); assert_eq!(get(&m,2),0);} }
