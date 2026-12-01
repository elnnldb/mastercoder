//! Lab 03-02 — Persist counter after successful window match
//! Failure modes: regress-counter · skip-persist · overflow-doc

#[derive(Debug, Clone)]
pub struct HotpState {
    pub counter: u64,
}

impl HotpState {
    pub fn commit_after_match(&mut self, matched: u64) -> Result<(), &'static str> {
        if matched < self.counter {
            return Err("regress-counter");
        }
        // next expected is matched+1
        self.counter = matched.saturating_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn advances() {
        let mut s = HotpState { counter: 0 };
        s.commit_after_match(3).unwrap();
        assert_eq!(s.counter, 4);
    }
    #[test]
    fn no_regress() {
        let mut s = HotpState { counter: 5 };
        assert_eq!(s.commit_after_match(2), Err("regress-counter"));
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

