//! Lab 13-02
pub fn ship(approved: bool) -> bool { approved }
#[cfg(test)] mod tests { use super::*; #[test] fn n(){assert!(!ship(false));} }
