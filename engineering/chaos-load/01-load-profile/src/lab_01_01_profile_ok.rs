//! Lab 01-01
pub struct Profile { pub rps: u32, pub concurrency: u32 }
pub fn ok(p: &Profile) -> bool { p.rps>0 && p.concurrency>0 }
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(ok(&Profile{rps:10,concurrency:2}));} #[test] fn n(){assert!(!ok(&Profile{rps:0,concurrency:2}));} }
