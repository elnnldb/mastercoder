pub fn gate(digest_pin: bool, nonroot: bool, privileged: bool, health: bool) -> bool {
    digest_pin && nonroot && !privileged && health
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(gate(true, true, false, true)); }
    #[test]
    fn n() { assert!(!gate(true, true, true, true)); }
}
