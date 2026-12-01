//! Lab 02-02 — account code format
pub fn code_ok(code: &str) -> bool {
    !code.is_empty() && code.len()<=8 && code.chars().all(|c| c.is_ascii_digit())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ok() { assert!(code_ok("1000")); }
    #[test]
    fn bad() { assert!(!code_ok("10a")); }
}
