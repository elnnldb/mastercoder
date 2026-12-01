//! Lab 01-02 — non-negative debit/credit fields
pub fn amounts_ok(debit: i64, credit: i64) -> bool { debit >= 0 && credit >= 0 && !(debit>0 && credit>0) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok_debit() { assert!(amounts_ok(5,0)); }
    #[test]
    fn both_sides() { assert!(!amounts_ok(5,5)); }
}
