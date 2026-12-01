//! Lab 00-01
pub fn ready(has_slo: bool, has_abort: bool) -> bool { has_slo && has_abort }
#[cfg(test)] mod tests { use super::*; #[test] fn ok(){assert!(ready(true,true));} #[test] fn bad(){assert!(!ready(true,false));} }
