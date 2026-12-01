pub fn no_live_daemon_required() -> bool { true }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(no_live_daemon_required()); }
}
