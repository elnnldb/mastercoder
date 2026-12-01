//! Lab 09-02 — One-time CAPTCHA token after solve
//! Failure modes: reuse · missing · empty-session

use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct CaptchaTokens {
    pub valid: HashSet<String>,
}

impl CaptchaTokens {
    pub fn mint(&mut self, session: &str, challenge: &str) -> Result<String, &'static str> {
        if session.is_empty() || challenge.is_empty() { return Err("empty-session"); }
        let tok = format!("{session}:{challenge}:ok");
        self.valid.insert(tok.clone());
        Ok(tok)
    }
    pub fn consume(&mut self, token: &str) -> Result<(), &'static str> {
        if token.is_empty() { return Err("missing"); }
        if !self.valid.remove(token) { return Err("reuse"); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_time() {
        let mut c = CaptchaTokens::default();
        let t = c.mint("s", "c").unwrap();
        assert!(c.consume(&t).is_ok());
        assert_eq!(c.consume(&t), Err("reuse"));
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

