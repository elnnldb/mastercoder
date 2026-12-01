//! Lab 06-02 — terminal state
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum St { Requires, Authorized, Captured, Voided }
pub fn terminal(s: St) -> bool { matches!(s, St::Captured|St::Voided) }
#[cfg(test)]
mod tests { use super::*; #[test] fn t(){assert!(terminal(St::Captured)); assert!(!terminal(St::Authorized));} }
