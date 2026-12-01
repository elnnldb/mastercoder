//! Lab 15-01 — Simple load generator
//!
//! **WHY:** Load tests are experiments — fixed N calls with timing beats vibes.
//! **WORKED EXAMPLE:** N=10 handler calls; returns latencies list length 10.
//! **HARD MODE:** Wipe; add concurrency; teach closed vs open model.

pub fn run_load<H, C>(n: usize, mut handler: H, mut clock: C) -> Vec<f64>
where
    H: FnMut(),
    C: FnMut() -> f64,
{
    let mut latencies = Vec::with_capacity(n);
    for _ in 0..n {
        let t0 = clock();
        handler();
        latencies.push(clock() - t0);
    }
    latencies
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    #[test]
    fn load() {
        let c = Rc::new(Cell::new(0usize));
        let c2 = c.clone();
        let clock_c = c.clone();
        let lats = run_load(10, || c2.set(c2.get() + 1), || clock_c.get() as f64);
        assert_eq!(lats.len(), 10);
        assert_eq!(c.get(), 10);
    }
}

