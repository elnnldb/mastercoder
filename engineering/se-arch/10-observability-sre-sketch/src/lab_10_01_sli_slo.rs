//! Lab 10-01 — SLI / SLO
//!
//! **WHY:** SLOs need measurable SLIs. Success-rate over a window.
//! **WORKED EXAMPLE:** 995/1000 successes → 99.5% vs 99.9% SLO fails.
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone, Copy)]
pub struct Sli {
    pub successes: u64,
    pub total: u64,
}

impl Sli {
    pub fn ratio(self) -> Result<f64, &'static str> {
        if self.total == 0 {
            return Err("total");
        }
        Ok(self.successes as f64 / self.total as f64)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Slo {
    pub target: f64,
}

impl Slo {
    pub fn met(self, sli: Sli) -> bool {
        sli.ratio().map(|r| r >= self.target).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slo() {
        let sli = Sli { successes: 995, total: 1000 };
        assert!((sli.ratio().unwrap() - 0.995).abs() < 1e-9);
        assert!(Slo { target: 0.99 }.met(sli));
        assert!(!Slo { target: 0.999 }.met(sli));
    }
}
