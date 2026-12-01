//! Lab 06-01 — intent transition
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum St { Requires, Authorized, Captured, Voided }
pub fn can(from: St, to: St) -> bool {
    matches!((from,to), (St::Requires, St::Authorized)|(St::Authorized, St::Captured)|(St::Authorized, St::Voided))
}
#[cfg(test)]
mod tests { use super::*; #[test] fn ok(){assert!(can(St::Requires,St::Authorized));} #[test] fn bad(){assert!(!can(St::Requires,St::Captured));} }
