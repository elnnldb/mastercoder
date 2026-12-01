//! Lab 16-01 — Throughput floor
//!
//! **WHY:** Delivery gates need a measurable throughput floor (host sketch).
//! **WORKED EXAMPLE:** Count bytes processed per synthetic “tick”.
//! **HARD MODE:** Wipe; rebuild measure + gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchResult {
    pub bytes: usize,
    pub ticks: usize,
}

impl BenchResult {
    pub fn throughput(&self) -> f64 {
        if self.ticks == 0 {
            0.0
        } else {
            self.bytes as f64 / self.ticks as f64
        }
    }
}

pub fn measure_skip_ws(input: &[u8], ticks: usize) -> BenchResult {
    let mut consumed = 0usize;
    for _ in 0..ticks {
        let mut i = 0;
        while i < input.len() {
            if input[i].is_ascii_whitespace() {
                i += 1;
            } else {
                break;
            }
        }
        consumed += i;
        // touch rest
        consumed += input.len().saturating_sub(i);
    }
    BenchResult {
        bytes: consumed,
        ticks,
    }
}

pub fn meets_floor(result: &BenchResult, floor: f64) -> bool {
    result.throughput() >= floor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floor_gate() {
        let r = measure_skip_ws(b"   abcdefgh", 100);
        assert!(r.bytes > 0);
        assert!(meets_floor(&r, 1.0));
        assert!(!meets_floor(&BenchResult { bytes: 1, ticks: 100 }, 1.0));
    }
}
