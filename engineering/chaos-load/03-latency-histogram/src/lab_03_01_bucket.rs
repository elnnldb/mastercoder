//! Lab 03-01 — Latency histogram percentiles
//! Failure modes: empty-hist · bad-bucket · p-out-of-range

#[derive(Debug, Clone)]
pub struct Hist { pub bounds: Vec<u64>, pub counts: Vec<u64> }

impl Hist {
    pub fn new(bounds: Vec<u64>) -> Result<Self, &'static str> {
        if bounds.len() < 2 { return Err("bad-bucket"); }
        for w in bounds.windows(2) { if w[0] >= w[1] { return Err("bad-bucket"); } }
        let counts = vec![0; bounds.len() - 1];
        Ok(Self { bounds, counts })
    }
    pub fn record(&mut self, v: u64) -> Result<(), &'static str> {
        for i in 0..self.counts.len() {
            if v < self.bounds[i + 1] {
                self.counts[i] = self.counts[i].saturating_add(1);
                return Ok(());
            }
        }
        *self.counts.last_mut().unwrap() = self.counts.last().unwrap().saturating_add(1);
        Ok(())
    }
    pub fn percentile(&self, p: u8) -> Result<u64, &'static str> {
        if p == 0 || p > 100 { return Err("p-out-of-range"); }
        let total: u64 = self.counts.iter().sum();
        if total == 0 { return Err("empty-hist"); }
        let target = ((total as u128) * p as u128).div_ceil(100) as u64;
        let mut acc = 0u64;
        for (i, c) in self.counts.iter().enumerate() {
            acc += *c;
            if acc >= target { return Ok(self.bounds[i + 1]); }
        }
        Ok(*self.bounds.last().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn p99() {
        let mut h = Hist::new(vec![0, 10, 50, 100, 1000]).unwrap();
        for _ in 0..98 { h.record(5).unwrap(); }
        h.record(80).unwrap();
        h.record(500).unwrap();
        assert!(h.percentile(99).unwrap() >= 100);
        assert_eq!(Hist::new(vec![1]).err(), Some("bad-bucket"));
    }
}
