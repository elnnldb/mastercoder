//! Lab 07-02 — Compose replay key from counter/timestep + code
//! Failure modes: empty-code · missing-id

pub fn replay_key(user_id: &str, counter_or_step: u64, code: &str) -> Result<String, &'static str> {
    if user_id.is_empty() { return Err("missing-id"); }
    if code.is_empty() { return Err("empty-code"); }
    Ok(format!("{user_id}:{counter_or_step}:{code}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builds() {
        assert_eq!(replay_key("u1", 42, "123456").unwrap(), "u1:42:123456");
        assert_eq!(replay_key("", 1, "1"), Err("missing-id"));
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

