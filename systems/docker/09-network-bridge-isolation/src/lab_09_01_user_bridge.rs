pub fn dns_name_ok(network: &str, use_default: bool) -> bool {
    !use_default && !network.is_empty()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(dns_name_ok("appnet", false)); }
    #[test]
    fn n() { assert!(!dns_name_ok("bridge", true)); }
}
