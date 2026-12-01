pub fn topic0_ok(t:&[u8])->bool{ t.len()==32 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(topic0_ok(&[0u8;32]));} }
