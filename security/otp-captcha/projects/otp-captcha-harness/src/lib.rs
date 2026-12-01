//! Adversarial OTP + CAPTCHA gates.

use std::collections::HashSet;

pub fn reject_replay(seen: &mut HashSet<String>, key: &str) -> Result<(), &'static str> {
    if key.is_empty() { return Err("empty"); }
    if !seen.insert(key.to_string()) { return Err("replay"); }
    Ok(())
}

pub fn captcha_bound(session: &str, challenge_session: &str, solved: bool) -> Result<(), &'static str> {
    if !solved { return Err("unsolved"); }
    if session.is_empty() || challenge_session.is_empty() { return Err("empty"); }
    if session != challenge_session { return Err("unbound"); }
    Ok(())
}

pub fn totp_vector_ok(code: &str, expected: &str) -> Result<(), &'static str> {
    if code != expected { return Err("vector-mismatch"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replay_and_bind() {
        let mut s = HashSet::new();
        assert!(reject_replay(&mut s, "u:1:123456").is_ok());
        assert_eq!(reject_replay(&mut s, "u:1:123456"), Err("replay"));
        assert_eq!(captcha_bound("s1", "s2", true), Err("unbound"));
        assert!(captcha_bound("s1", "s1", true).is_ok());
    }
    #[test]
    fn vector() {
        assert!(totp_vector_ok("94287082", "94287082").is_ok());
        assert_eq!(totp_vector_ok("00000000", "94287082"), Err("vector-mismatch"));
    }
}
