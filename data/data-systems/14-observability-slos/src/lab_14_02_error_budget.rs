//! Lab 14-02 — Error budget burn
//!
//! **WHY:** Error budgets turn reliability into a spendable resource.
//! **WORKED EXAMPLE:** SLO 99%; 1000 requests 20 errors → budget burned.
//! **HARD MODE:** Wipe; add burn-rate alerts; teach multi-window burn.

pub struct ErrorBudget {
    pub slo: f64,
    pub total: usize,
    pub errors: usize,
}

impl ErrorBudget {
    pub fn new(slo: f64) -> Self {
        assert!(slo > 0.0 && slo <= 1.0, "slo");
        Self { slo, total: 0, errors: 0 }
    }
    pub fn record(&mut self, ok: bool) {
        self.total += 1;
        if !ok {
            self.errors += 1;
        }
    }
    pub fn availability(&self) -> f64 {
        if self.total == 0 { 1.0 } else { (self.total - self.errors) as f64 / self.total as f64 }
    }
    pub fn budget_remaining(&self) -> f64 {
        let allowed = (1.0 - self.slo) * self.total as f64;
        (allowed - self.errors as f64).max(0.0)
    }
    pub fn burned(&self) -> bool {
        self.budget_remaining() <= 0.0 && self.total > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget() {
        let mut b = ErrorBudget::new(0.99);
        for _ in 0..980 { b.record(true); }
        for _ in 0..20 { b.record(false); }
        assert!(b.burned());
        assert!((b.availability() - 0.98).abs() < 1e-9);
    }
}

