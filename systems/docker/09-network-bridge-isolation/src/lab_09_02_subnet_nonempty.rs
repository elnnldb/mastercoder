pub fn subnet_ok(cidr: &str) -> bool { cidr.contains('/') && !cidr.is_empty() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(subnet_ok("172.18.0.0/16")); }
    #[test]
    fn n() { assert!(!subnet_ok("")); }
}
