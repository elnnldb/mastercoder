//! Lab 03-01 — next journal id
pub fn next_id(last: u64) -> Option<u64> { last.checked_add(1) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok() { assert_eq!(next_id(7), Some(8)); }
}
