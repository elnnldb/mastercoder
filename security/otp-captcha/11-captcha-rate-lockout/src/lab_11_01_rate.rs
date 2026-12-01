//! Lab 11-01 — CAPTCHA attempt rate limit
//! Failure modes: over-rate · window-zero · empty-id

#[derive(Debug, Clone)]
pub struct RateWindow { pub count: u32, pub window_start: u64 }

pub fn allow_attempt(
    state: &mut RateWindow,
    now: u64,
    window_ms: u64,
    max: u32,
    id: &str,
) -> Result<(), &'static str> {
    if id.is_empty() { return Err("empty-id"); }
    if window_ms == 0 { return Err("window-zero"); }
    if max == 0 { return Err("max-zero"); }
    if now.saturating_sub(state.window_start) >= window_ms {
        state.window_start = now;
        state.count = 0;
    }
    if state.count >= max { return Err("over-rate"); }
    state.count += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limits() {
        let mut s = RateWindow { count: 0, window_start: 0 };
        assert!(allow_attempt(&mut s, 10, 1000, 2, "ip").is_ok());
        assert!(allow_attempt(&mut s, 11, 1000, 2, "ip").is_ok());
        assert_eq!(allow_attempt(&mut s, 12, 1000, 2, "ip"), Err("over-rate"));
        assert!(allow_attempt(&mut s, 2000, 1000, 2, "ip").is_ok());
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

