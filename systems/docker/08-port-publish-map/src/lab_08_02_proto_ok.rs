pub fn proto_ok(p: &str) -> bool { matches!(p, "tcp" | "udp") }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(proto_ok("tcp")); }
    #[test]
    fn n() { assert!(!proto_ok("sctp")); }
}
