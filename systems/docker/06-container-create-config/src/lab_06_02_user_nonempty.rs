pub fn user_ok(u: &str) -> bool { !u.trim().is_empty() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(user_ok("1000:1000")); }
    #[test]
    fn n() { assert!(!user_ok("")); }
}
