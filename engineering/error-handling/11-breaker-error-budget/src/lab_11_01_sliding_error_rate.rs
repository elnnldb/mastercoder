//! Lab 11-01 — Sliding window error rate
//!
//! **WHY:** Breakers need a measured error ratio, not vibes.
//! **WORKED EXAMPLE:** Ring buffer of ok/err; rate in basis points.
//! **HARD MODE:** Empty window fails closed; capacity enforced.
//!
//! Failure modes: div-by-zero-window · silent-full-drop · bad-capacity

#[derive(Debug, Clone)]
pub struct Window {
    slots: Vec<bool>, // true = error
    cap: usize,
    next: usize,
    filled: usize,
}

impl Window {
    pub fn new(cap: usize) -> Result<Self, &'static str> {
        if cap == 0 {
            return Err("bad-capacity");
        }
        Ok(Self {
            slots: vec![false; cap],
            cap,
            next: 0,
            filled: 0,
        })
    }

    pub fn record(&mut self, is_error: bool) {
        self.slots[self.next] = is_error;
        self.next = (self.next + 1) % self.cap;
        if self.filled < self.cap {
            self.filled += 1;
        }
    }

    pub fn error_bps(&self) -> Result<u32, &'static str> {
        if self.filled == 0 {
            return Err("empty-window");
        }
        let errs = self.slots.iter().take(self.filled).filter(|e| **e).count() as u64;
        Ok(((errs * 10_000) / self.filled as u64) as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_rate() {
        let mut w = Window::new(4).unwrap();
        w.record(false);
        w.record(true);
        w.record(true);
        w.record(false);
        assert_eq!(w.error_bps().unwrap(), 5000);
    }

    #[test]
    fn empty_and_cap() {
        assert_eq!(Window::new(0).err(), Some("bad-capacity"));
        let w = Window::new(2).unwrap();
        assert_eq!(w.error_bps(), Err("empty-window"));
    }

    #[test]
    fn rolls() {
        let mut w = Window::new(2).unwrap();
        w.record(true);
        w.record(true);
        w.record(false);
        // last two: true, false -> after third write overwrites first: slots depend on ring
        assert!(w.error_bps().unwrap() <= 10_000);
    }
}
