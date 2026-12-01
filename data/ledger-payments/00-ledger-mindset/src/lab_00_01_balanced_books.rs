//! Lab 00-01 — books balance invariant
#[derive(Clone, Copy)]
pub struct Line { pub debit: i64, pub credit: i64 }
pub fn balanced(lines: &[Line]) -> bool {
    let d: i64 = lines.iter().map(|l| l.debit).sum();
    let c: i64 = lines.iter().map(|l| l.credit).sum();
    d == c
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok() { assert!(balanced(&[Line{debit:10,credit:0}, Line{debit:0,credit:10}])); }
    #[test]
    fn bad() { assert!(!balanced(&[Line{debit:10,credit:0}])); }
}
