//! Lab 09-01 — CALL gas stipend cap
//!
//! **WHY:** External calls forward a capped gas stipend so callees cannot burn
//! the caller's entire remaining gas (63/64 rule façade simplified here).
//! **WORKED EXAMPLE:** need=10, remaining=100, stipend=50 → ok; need=60 → reject.
//! **HARD MODE:** Wipe; rebuild GasMeter + capped_call with Result.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GasErr {
    ExceedsStipend { need: u64, stipend: u64 },
    ExceedsRemaining { need: u64, remaining: u64 },
    ZeroStipend,
    ZeroRemaining,
}

#[derive(Debug, Clone)]
pub struct GasMeter {
    pub remaining: u64,
    pub stipend_cap: u64,
}

impl GasMeter {
    pub fn new(remaining: u64, stipend_cap: u64) -> Result<Self, GasErr> {
        if remaining == 0 {
            return Err(GasErr::ZeroRemaining);
        }
        if stipend_cap == 0 {
            return Err(GasErr::ZeroStipend);
        }
        Ok(Self {
            remaining,
            stipend_cap,
        })
    }

    /// Gas forwarded = min(need, stipend_cap, remaining).
    pub fn forward_budget(&self, need: u64) -> Result<u64, GasErr> {
        if need > self.stipend_cap {
            return Err(GasErr::ExceedsStipend {
                need,
                stipend: self.stipend_cap,
            });
        }
        if need > self.remaining {
            return Err(GasErr::ExceedsRemaining {
                need,
                remaining: self.remaining,
            });
        }
        Ok(need)
    }

    pub fn capped_call(&mut self, need: u64) -> Result<u64, GasErr> {
        let fwd = self.forward_budget(need)?;
        self.remaining -= fwd;
        Ok(fwd)
    }
}

pub fn call_ok(need: u64, remaining: u64, stipend: u64) -> bool {
    need <= stipend && need <= remaining && stipend > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn call_within_stipend() {
        assert!(call_ok(10, 100, 50));
        let mut m = GasMeter::new(100, 50).unwrap();
        assert_eq!(m.capped_call(10).unwrap(), 10);
        assert_eq!(m.remaining, 90);
    }

    #[test]
    fn rejects_over_stipend_and_remaining() {
        assert!(!call_ok(60, 100, 50));
        let mut m = GasMeter::new(100, 50).unwrap();
        assert!(matches!(
            m.capped_call(60),
            Err(GasErr::ExceedsStipend { .. })
        ));
        let mut m2 = GasMeter::new(5, 50).unwrap();
        assert!(matches!(
            m2.capped_call(10),
            Err(GasErr::ExceedsRemaining { .. })
        ));
        assert!(matches!(GasMeter::new(10, 0), Err(GasErr::ZeroStipend)));
    }
}
