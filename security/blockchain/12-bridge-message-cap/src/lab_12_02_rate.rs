//! Lab 12-02 — bridge sequence replay window
//!
//! **WHY:** Bridged messages carry a sequence. Replays and gaps enable
//! double-credit or stuck funds. A sliding window admits next seq and
//! rejects already-seen or too-far-ahead values.
//! **WORKED EXAMPLE:** window=3, next=5; accept 5,6,7; reject 4 (replay)
//! and 8 (beyond window).
//! **HARD MODE:** Wipe; rebuild `ReplayWindow::admit`.
//! DEFENSIVE LAB — in-memory window only.

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayErr {
    ZeroWindow,
    Replay(u64),
    BeyondWindow { seq: u64, max_allowed: u64 },
    RateExceeded { count: u32, max: u32 },
}

#[derive(Debug, Clone)]
pub struct ReplayWindow {
    next_seq: u64,
    window: u64,
    seen: BTreeSet<u64>,
    admits_in_epoch: u32,
    max_per_epoch: u32,
}

impl ReplayWindow {
    pub fn new(next_seq: u64, window: u64, max_per_epoch: u32) -> Result<Self, ReplayErr> {
        if window == 0 {
            return Err(ReplayErr::ZeroWindow);
        }
        Ok(Self {
            next_seq,
            window,
            seen: BTreeSet::new(),
            admits_in_epoch: 0,
            max_per_epoch,
        })
    }

    pub fn next_seq(&self) -> u64 {
        self.next_seq
    }

    pub fn admit(&mut self, seq: u64) -> Result<(), ReplayErr> {
        if self.max_per_epoch > 0 && self.admits_in_epoch >= self.max_per_epoch {
            return Err(ReplayErr::RateExceeded {
                count: self.admits_in_epoch,
                max: self.max_per_epoch,
            });
        }
        if seq < self.next_seq || self.seen.contains(&seq) {
            return Err(ReplayErr::Replay(seq));
        }
        let max_allowed = self.next_seq.saturating_add(self.window - 1);
        if seq > max_allowed {
            return Err(ReplayErr::BeyondWindow { seq, max_allowed });
        }
        self.seen.insert(seq);
        self.admits_in_epoch = self.admits_in_epoch.saturating_add(1);
        // Advance contiguous frontier.
        while self.seen.contains(&self.next_seq) {
            self.seen.remove(&self.next_seq);
            self.next_seq = self.next_seq.saturating_add(1);
        }
        Ok(())
    }

    pub fn reset_epoch(&mut self) {
        self.admits_in_epoch = 0;
    }
}

/// Legacy façade: rate check only.
pub fn rate_ok(count: u32, max: u32) -> bool {
    count <= max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_in_order_and_rejects_replay() {
        let mut w = ReplayWindow::new(5, 3, 100).unwrap();
        w.admit(5).unwrap();
        assert_eq!(w.next_seq(), 6);
        assert_eq!(w.admit(5), Err(ReplayErr::Replay(5)));
        w.admit(6).unwrap();
        w.admit(7).unwrap();
        assert_eq!(w.next_seq(), 8);
    }

    #[test]
    fn rejects_beyond_window_and_out_of_order_ok_within() {
        let mut w = ReplayWindow::new(1, 3, 100).unwrap();
        // Out of order but inside window: admit 3 then 1,2
        w.admit(3).unwrap();
        assert_eq!(w.next_seq(), 1);
        assert_eq!(
            w.admit(4),
            Err(ReplayErr::BeyondWindow {
                seq: 4,
                max_allowed: 3
            })
        );
        w.admit(1).unwrap();
        w.admit(2).unwrap();
        assert_eq!(w.next_seq(), 4);
    }

    #[test]
    fn rate_limit_and_legacy() {
        assert_eq!(ReplayWindow::new(0, 0, 1).err(), Some(ReplayErr::ZeroWindow));
        let mut w = ReplayWindow::new(0, 10, 2).unwrap();
        w.admit(0).unwrap();
        w.admit(1).unwrap();
        assert_eq!(
            w.admit(2),
            Err(ReplayErr::RateExceeded { count: 2, max: 2 })
        );
        w.reset_epoch();
        w.admit(2).unwrap();
        assert!(rate_ok(1, 5));
        assert!(!rate_ok(6, 5));
    }
}
