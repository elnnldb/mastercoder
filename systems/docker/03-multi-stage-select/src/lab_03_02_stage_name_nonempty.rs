pub fn stage_ok(name: &str) -> bool { !name.trim().is_empty() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(stage_ok("runtime")); }
    #[test]
    fn n() { assert!(!stage_ok("  ")); }
}
