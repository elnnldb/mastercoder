//! Lab 13-02 — fail closed default
pub fn default_deny(approved: bool) -> bool { approved }
#[cfg(test)]
mod tests { use super::*; #[test] fn d(){assert!(!default_deny(false));} }
