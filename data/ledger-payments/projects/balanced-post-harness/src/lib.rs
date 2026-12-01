//! Capstone: reject unbalanced posts.
pub fn balanced(debits: &[i64], credits: &[i64]) -> bool {
    debits.iter().sum::<i64>() == credits.iter().sum::<i64>()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok() { assert!(balanced(&[10,0], &[0,10])); }
    #[test]
    fn bad() { assert!(!balanced(&[10], &[0])); }
}
