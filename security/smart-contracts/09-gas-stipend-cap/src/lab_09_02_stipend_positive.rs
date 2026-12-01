//! Lab 09-02 — Positive stipend + remaining gas accounting
//!
//! **WHY:** A zero stipend is meaningless and often a misconfiguration. Track
//! cumulative forwarded gas and reject when the cap is exhausted.
//! **WORKED EXAMPLE:** stipend=30; two calls of 10 → ok; third 15 → exceeds.
//! **HARD MODE:** Wipe; rebuild StipendPool with take/refund.

use crate::lab_09_01_stipend::{GasErr, GasMeter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PoolErr {
    Gas(GasErr),
    CapExhausted { used: u64, cap: u64 },
}

#[derive(Debug, Clone)]
pub struct StipendPool {
    meter: GasMeter,
    used: u64,
}

impl StipendPool {
    pub fn open(remaining: u64, stipend: u64) -> Result<Self, PoolErr> {
        if stipend == 0 {
            return Err(PoolErr::Gas(GasErr::ZeroStipend));
        }
        Ok(Self {
            meter: GasMeter::new(remaining, stipend).map_err(PoolErr::Gas)?,
            used: 0,
        })
    }

    pub fn take(&mut self, need: u64) -> Result<u64, PoolErr> {
        let fwd = self.meter.capped_call(need).map_err(PoolErr::Gas)?;
        self.used = self.used.saturating_add(fwd);
        Ok(fwd)
    }

    pub fn refund(&mut self, amount: u64) {
        let give = amount.min(self.used);
        self.used -= give;
        self.meter.remaining = self.meter.remaining.saturating_add(give);
    }

    pub fn used(&self) -> u64 {
        self.used
    }

    pub fn stipend_cap(&self) -> u64 {
        self.meter.stipend_cap
    }
}

pub fn stipend_ok(s: u64) -> bool {
    s > 0
}

/// Ensure stipend is positive and within a configured max.
pub fn validate_stipend(s: u64, max: u64) -> Result<u64, GasErr> {
    if s == 0 {
        return Err(GasErr::ZeroStipend);
    }
    if s > max {
        return Err(GasErr::ExceedsStipend {
            need: s,
            stipend: max,
        });
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_stipend_accounting() {
        assert!(stipend_ok(1));
        assert!(!stipend_ok(0));
        let mut p = StipendPool::open(100, 30).unwrap();
        assert_eq!(p.take(10).unwrap(), 10);
        assert_eq!(p.take(10).unwrap(), 10);
        assert_eq!(p.used(), 20);
        p.refund(5);
        assert_eq!(p.used(), 15);
        assert_eq!(validate_stipend(20, 50).unwrap(), 20);
    }

    #[test]
    fn rejects_zero_and_over_cap() {
        assert!(matches!(
            StipendPool::open(100, 0),
            Err(PoolErr::Gas(GasErr::ZeroStipend))
        ));
        let mut p = StipendPool::open(100, 30).unwrap();
        assert!(matches!(
            p.take(40),
            Err(PoolErr::Gas(GasErr::ExceedsStipend { .. }))
        ));
        assert!(matches!(
            validate_stipend(0, 10),
            Err(GasErr::ZeroStipend)
        ));
    }
}
