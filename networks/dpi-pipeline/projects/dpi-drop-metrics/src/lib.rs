//! DPI drop metrics — AUTHORIZED LAB ONLY; never silent loss.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason { RingFull, Oversize, PolicyDeny }

#[derive(Debug, Default)]
pub struct Counters { pub ring_full: u64, pub oversize: u64, pub policy_deny: u64 }

impl Counters {
    pub fn bump(&mut self, r: Reason) {
        match r {
            Reason::RingFull => self.ring_full += 1,
            Reason::Oversize => self.oversize += 1,
            Reason::PolicyDeny => self.policy_deny += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit() {
        let mut c = Counters::default();
        c.bump(Reason::RingFull);
        c.bump(Reason::Oversize);
        assert_eq!(c.ring_full, 1);
        assert_eq!(c.oversize, 1);
    }
}
