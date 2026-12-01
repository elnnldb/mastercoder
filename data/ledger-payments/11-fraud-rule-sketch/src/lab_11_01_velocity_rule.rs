//! Lab 11-01 — velocity fraud rules (count + amount)
//!
//! **WHY:** Card-not-present abuse often shows as burst count/amount in a
//! window. Trip when either threshold is exceeded; fail closed on bad config.
//! **WORKED EXAMPLE:** max_count=5, max_amount=1000; 6 txs → CountTrip;
//! 3 txs totaling 1500 → AmountTrip.
//! **HARD MODE:** Wipe; rebuild `VelocityGuard::observe`.
//! NO PAN — opaque account keys + minor amounts only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VelocityErr {
    BadConfig,
    CountTrip { count: u32, max: u32 },
    AmountTrip { sum: i64, max: i64 },
}

#[derive(Debug, Clone)]
pub struct VelocityGuard {
    max_count: u32,
    max_amount: i64,
    count: u32,
    sum: i64,
    tripped: bool,
}

impl VelocityGuard {
    pub fn new(max_count: u32, max_amount: i64) -> Result<Self, VelocityErr> {
        if max_count == 0 || max_amount <= 0 {
            return Err(VelocityErr::BadConfig);
        }
        Ok(Self {
            max_count,
            max_amount,
            count: 0,
            sum: 0,
            tripped: false,
        })
    }

    pub fn observe(&mut self, amount_minor: i64) -> Result<(), VelocityErr> {
        if amount_minor <= 0 {
            return Err(VelocityErr::BadConfig);
        }
        if self.tripped {
            return Err(VelocityErr::CountTrip {
                count: self.count,
                max: self.max_count,
            });
        }
        self.count = self.count.saturating_add(1);
        self.sum = self.sum.saturating_add(amount_minor);
        if self.count > self.max_count {
            self.tripped = true;
            return Err(VelocityErr::CountTrip {
                count: self.count,
                max: self.max_count,
            });
        }
        if self.sum > self.max_amount {
            self.tripped = true;
            return Err(VelocityErr::AmountTrip {
                sum: self.sum,
                max: self.max_amount,
            });
        }
        Ok(())
    }

    pub fn reset_window(&mut self) {
        self.count = 0;
        self.sum = 0;
        self.tripped = false;
    }

    pub fn snapshot(&self) -> (u32, i64, bool) {
        (self.count, self.sum, self.tripped)
    }
}

/// Legacy façade.
pub fn deny_velocity(count_1h: u32, max: u32) -> bool {
    count_1h > max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_under_thresholds() {
        let mut g = VelocityGuard::new(5, 1000).unwrap();
        g.observe(100).unwrap();
        g.observe(200).unwrap();
        assert_eq!(g.snapshot(), (2, 300, false));
        assert!(!deny_velocity(2, 5));
    }

    #[test]
    fn trips_on_count() {
        let mut g = VelocityGuard::new(2, 10_000).unwrap();
        g.observe(1).unwrap();
        g.observe(1).unwrap();
        assert_eq!(
            g.observe(1),
            Err(VelocityErr::CountTrip { count: 3, max: 2 })
        );
        assert!(deny_velocity(10, 5));
    }

    #[test]
    fn trips_on_amount_and_bad_config() {
        let mut g = VelocityGuard::new(10, 500).unwrap();
        g.observe(400).unwrap();
        assert_eq!(
            g.observe(200),
            Err(VelocityErr::AmountTrip { sum: 600, max: 500 })
        );
        assert_eq!(VelocityGuard::new(0, 100).err(), Some(VelocityErr::BadConfig));
        g.reset_window();
        assert_eq!(g.snapshot(), (0, 0, false));
    }
}
