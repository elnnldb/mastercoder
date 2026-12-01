//! Lab 17-01 — Percent weight traffic split
//!
//! **WHY:** Canaries receive a controlled % of traffic.
//! **WORKED EXAMPLE:** Split by percent weight (stable + canary = 100).
//! **HARD MODE:** Wipe; rebuild percent splitter.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    Stable,
    Canary,
}

#[derive(Debug, Clone, Copy)]
pub struct Split {
    pub canary_percent: u8, // 0..=100
}

impl Split {
    pub fn new(canary_percent: u8) -> Result<Self, &'static str> {
        if canary_percent > 100 {
            return Err("percent > 100");
        }
        Ok(Self { canary_percent })
    }

    /// Deterministic pick from a 0..100 roll.
    pub fn pick(&self, roll_0_99: u8) -> Lane {
        let r = roll_0_99 % 100;
        if r < self.canary_percent {
            Lane::Canary
        } else {
            Lane::Stable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_percent_canary() {
        let s = Split::new(10).unwrap();
        assert_eq!(s.pick(0), Lane::Canary);
        assert_eq!(s.pick(9), Lane::Canary);
        assert_eq!(s.pick(10), Lane::Stable);
        assert!(Split::new(101).is_err());
    }
}
