//! Lab 12-02 — Logical question challenge verify
//! Failure modes: mismatch · empty · expired

#[derive(Debug, Clone)]
pub struct LogicChal {
    pub prompt: String,
    pub answer_norm: String,
    pub expires_at: u64,
}

pub fn normalize(s: &str) -> String {
    s.trim().to_ascii_lowercase()
}

pub fn verify(ch: &LogicChal, answer: &str, now: u64) -> Result<(), &'static str> {
    if answer.trim().is_empty() { return Err("empty"); }
    if now > ch.expires_at { return Err("expired"); }
    if normalize(answer) != ch.answer_norm { return Err("mismatch"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verifies() {
        let ch = LogicChal { prompt: "2+3?".into(), answer_norm: "5".into(), expires_at: 100 };
        assert!(verify(&ch, " 5 ", 50).is_ok());
        assert_eq!(verify(&ch, "6", 50), Err("mismatch"));
        assert_eq!(verify(&ch, "5", 200), Err("expired"));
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

