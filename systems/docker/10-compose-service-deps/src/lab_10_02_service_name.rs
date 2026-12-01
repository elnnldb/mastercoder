pub fn service_name_ok(n: &str) -> bool {
    !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(service_name_ok("api-1")); }
    #[test]
    fn n() { assert!(!service_name_ok("")); }
}
