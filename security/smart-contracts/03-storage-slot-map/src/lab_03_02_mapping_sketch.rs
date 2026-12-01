pub fn mapping_slot(base:u64, key:u64)->u64{ base.wrapping_add(key.wrapping_mul(0x9e3779b97f4a7c15)) }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert_ne!(mapping_slot(0,1), mapping_slot(0,2));} }
