//! Lab 10-02 — Streaming aggregator
//!
//! **WHY:** Streaming updates running state per event — no full recompute.
//! **WORKED EXAMPLE:** sum/count/avg after sequence; reset clears.
//! **HARD MODE:** Wipe; add tumbling window emit; teach exactly-once state.

#[derive(Default)]
pub struct StreamingAvg {
    pub count: usize,
    pub total: f64,
}

impl StreamingAvg {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, x: f64) -> f64 {
        self.count += 1;
        self.total += x;
        self.avg()
    }
    pub fn avg(&self) -> f64 {
        if self.count == 0 { 0.0 } else { self.total / self.count as f64 }
    }
    pub fn reset(&mut self) {
        self.count = 0;
        self.total = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_avg() {
        let mut s = StreamingAvg::new();
        assert_eq!(s.add(2.0), 2.0);
        assert_eq!(s.add(4.0), 3.0);
        s.reset();
        assert_eq!(s.avg(), 0.0);
    }
}

