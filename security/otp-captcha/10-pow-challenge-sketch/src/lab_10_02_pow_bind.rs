//! Lab 10-02 — Bind PoW solution to challenge id
//! Failure modes: id-mismatch · expired · empty

#[derive(Debug, Clone)]
pub struct PowChallenge { pub id: String, pub expires_at: u64, pub diff: u32 }

pub fn accept(ch: &PowChallenge, id: &str, now: u64, work_ok: bool) -> Result<(), &'static str> {
    if id.is_empty() || ch.id.is_empty() { return Err("empty"); }
    if id != ch.id { return Err("id-mismatch"); }
    if now > ch.expires_at { return Err("expired"); }
    if !work_ok { return Err("insufficient-work"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gates() {
        let ch = PowChallenge { id: "c1".into(), expires_at: 100, diff: 8 };
        assert!(accept(&ch, "c1", 50, true).is_ok());
        assert_eq!(accept(&ch, "c2", 50, true), Err("id-mismatch"));
        assert_eq!(accept(&ch, "c1", 200, true), Err("expired"));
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

