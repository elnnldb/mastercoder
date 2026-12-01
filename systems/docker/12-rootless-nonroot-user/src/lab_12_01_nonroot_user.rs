pub fn is_nonroot(user: &str) -> bool {
    if user.is_empty() || user == "root" || user == "0" || user.starts_with("0:") {
        return false;
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(is_nonroot("1000:1000")); }
    #[test]
    fn n() {
        assert!(!is_nonroot("root"));
        assert!(!is_nonroot("0"));
    }
}
