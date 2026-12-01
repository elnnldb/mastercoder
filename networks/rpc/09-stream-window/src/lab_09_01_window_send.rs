//! Lab 09-01 — Stream send window
//!
//! **WHY:** Ignoring backpressure buffers unbounded memory.
//! **HARD MODE:** Wipe; rebuild StreamWindow.

#[derive(Debug)]
pub struct StreamWindow {
    avail: u32,
}

impl StreamWindow {
    pub fn new(initial: u32) -> Self {
        Self { avail: initial }
    }

    pub fn try_send(&mut self) -> Result<(), &'static str> {
        if self.avail == 0 {
            return Err("window-exhausted");
        }
        self.avail -= 1;
        Ok(())
    }

    pub fn credit(&mut self, n: u32) {
        self.avail = self.avail.saturating_add(n);
    }

    pub fn available(&self) -> u32 {
        self.avail
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn send_and_exhaust() {
        let mut w = StreamWindow::new(2);
        assert!(w.try_send().is_ok());
        assert!(w.try_send().is_ok());
        assert_eq!(w.try_send(), Err("window-exhausted"));
        w.credit(1);
        assert!(w.try_send().is_ok());
    }
}
