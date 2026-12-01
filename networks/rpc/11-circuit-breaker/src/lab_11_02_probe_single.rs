//! Lab 11-02 — Half-open single probe
//!
//! **WHY:** Concurrent half-open probes defeat the breaker.
//! **HARD MODE:** Wipe; rebuild probe gate.

#[derive(Debug, Default)]
pub struct HalfOpenProbe {
    inflight: bool,
}

impl HalfOpenProbe {
    pub fn try_acquire(&mut self) -> bool {
        if self.inflight {
            false
        } else {
            self.inflight = true;
            true
        }
    }

    pub fn release(&mut self) {
        self.inflight = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_probe() {
        let mut p = HalfOpenProbe::default();
        assert!(p.try_acquire());
        assert!(!p.try_acquire());
        p.release();
        assert!(p.try_acquire());
    }
}
