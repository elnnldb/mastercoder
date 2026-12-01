//! Lab 13-02 — Rate credit window
//!
//! **WHY:** Throttle submit rate with replenishing credits (SMPP / SMSC practice).
//! **WORKED EXAMPLE:** Discrete credit bucket per tick.
//! **HARD MODE:** Wipe; rebuild.

#[derive(Debug)]
pub struct RateCredit {
    pub capacity: u32,
    pub credits: u32,
    pub refill_per_tick: u32,
}

impl RateCredit {
    pub fn new(capacity: u32, refill_per_tick: u32) -> Self {
        Self {
            capacity,
            credits: capacity,
            refill_per_tick,
        }
    }

    pub fn tick(&mut self) {
        self.credits = (self.credits + self.refill_per_tick).min(self.capacity);
    }

    pub fn try_take(&mut self, n: u32) -> bool {
        if self.credits >= n {
            self.credits -= n;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_and_refills() {
        let mut r = RateCredit::new(2, 1);
        assert!(r.try_take(1));
        assert!(r.try_take(1));
        assert!(!r.try_take(1));
        r.tick();
        assert!(r.try_take(1));
    }
}
