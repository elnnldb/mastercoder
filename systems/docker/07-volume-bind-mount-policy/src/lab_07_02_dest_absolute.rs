pub fn dest_absolute(d: &str) -> bool { d.starts_with('/') }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(dest_absolute("/app")); }
    #[test]
    fn n() { assert!(!dest_absolute("app")); }
}
