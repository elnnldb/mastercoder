pub fn privileged_denied(privileged: bool) -> bool { !privileged }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn y() { assert!(privileged_denied(false)); }
    #[test]
    fn n() { assert!(!privileged_denied(true)); }
}
