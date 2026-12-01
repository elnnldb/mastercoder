//! Lab 11-02 — Progressive lockout after CAPTCHA failures
//! Failure modes: locked · empty-id · zero-threshold

#[derive(Debug, Clone)]
pub struct Lockout {
    pub failures: u32,
    pub locked_until: u64,
}

pub fn on_failure(st: &mut Lockout, now: u64, threshold: u32, lock_ms: u64, id: &str) -> Result<(), &'static str> {
    if id.is_empty() { return Err("empty-id"); }
    if threshold == 0 { return Err("zero-threshold"); }
    if now < st.locked_until { return Err("locked"); }
    st.failures = st.failures.saturating_add(1);
    if st.failures >= threshold {
        st.locked_until = now.saturating_add(lock_ms);
        st.failures = 0;
        return Err("locked");
    }
    Ok(())
}

pub fn on_success(st: &mut Lockout) {
    st.failures = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locks() {
        let mut s = Lockout { failures: 0, locked_until: 0 };
        assert!(on_failure(&mut s, 0, 2, 100, "u").is_ok());
        assert_eq!(on_failure(&mut s, 1, 2, 100, "u"), Err("locked"));
        assert_eq!(on_failure(&mut s, 50, 2, 100, "u"), Err("locked"));
        assert!(on_failure(&mut s, 200, 2, 100, "u").is_ok());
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

