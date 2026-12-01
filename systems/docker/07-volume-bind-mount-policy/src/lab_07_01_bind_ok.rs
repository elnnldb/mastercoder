pub fn bind_allowed(host: &str, dest: &str, ro: bool) -> bool {
    if !(host.starts_with('/') && dest.starts_with('/')) {
        return false;
    }
    if host.contains("/.ssh") && !ro {
        return false;
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(bind_allowed("/data", "/app/data", false)); }
    #[test]
    fn ssh() {
        assert!(!bind_allowed("/home/u/.ssh", "/keys", false));
        assert!(bind_allowed("/home/u/.ssh", "/keys", true));
    }
}
