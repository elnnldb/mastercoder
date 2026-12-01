//! Lab 09-01 — Per-key sample
//!
//! **WHY:** Hot keys need deterministic sampling.
//! **WORKED EXAMPLE:** Keep 1 of N per key.
//! **HARD MODE:** Wipe; rebuild Sampler.
//! **FIDELITY:** Deterministic counter sample sketch.

#[derive(Debug, Default)]
pub struct Sampler {
    counts: std::collections::BTreeMap<String, u64>,
    pub every_n: u64,
}

impl Sampler {
    pub fn new(every_n: u64) -> Self {
        Self {
            counts: Default::default(),
            every_n: every_n.max(1),
        }
    }

    /// Returns true when this event should be kept.
    pub fn keep(&mut self, key: &str) -> bool {
        let c = self.counts.entry(key.to_string()).or_insert(0);
        *c = c.saturating_add(1);
        (*c - 1) % self.every_n == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_one_of_n() {
        let mut s = Sampler::new(3);
        let decisions: Vec<bool> = (0..6).map(|_| s.keep("api")).collect();
        assert_eq!(decisions, vec![true, false, false, true, false, false]);
    }

    #[test]
    fn keys_are_independent() {
        let mut s = Sampler::new(2);
        assert!(s.keep("a"));
        assert!(s.keep("b"));
        assert!(!s.keep("a"));
    }
}
