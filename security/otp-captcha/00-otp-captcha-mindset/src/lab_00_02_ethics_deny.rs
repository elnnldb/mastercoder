//! Lab 00-02 — Ethics deny list for this track
//! Failure modes: bypass-kit · solver-farm · secret-exfil-label

pub fn deny_lab_topic(topic: &str) -> Result<(), &'static str> {
    match topic {
        "hotp-verify" | "totp-verify" | "captcha-issue" | "captcha-verify" | "rate-lockout" => Ok(()),
        "otp-bruteforce-kit" | "captcha-solver-farm" | "sim-swap-guide" | "mfa-bypass-poc" => Err("ethics-deny"),
        "" => Err("empty-topic"),
        _ => Err("unknown-topic"),
    }
}

pub fn ship_ok(flags: &[bool]) -> bool {
    flags.len() == 4 && flags.iter().all(|f| *f)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allows_defensive() {
        assert!(deny_lab_topic("totp-verify").is_ok());
        assert_eq!(deny_lab_topic("captcha-solver-farm"), Err("ethics-deny"));
    }
    #[test]
    fn ship_gate() {
        assert!(ship_ok(&[true, true, true, true]));
        assert!(!ship_ok(&[true, true, false, true]));
    }
}


pub fn reject_empty(s: &str) -> Result<&str, &'static str> {
    if s.trim().is_empty() { Err("empty") } else { Ok(s) }
}

pub fn clamp_u32(v: u32, max: u32) -> Result<u32, &'static str> {
    if max == 0 { return Err("zero-max"); }
    if v > max { Err("over-max") } else { Ok(v) }
}

#[cfg(test)]
mod hardened_extra {
    use super::*;
    #[test]
    fn empty_and_clamp() {
        assert_eq!(reject_empty("  "), Err("empty"));
        assert_eq!(clamp_u32(3, 2), Err("over-max"));
        assert_eq!(clamp_u32(1, 2).unwrap(), 1);
    }
}

