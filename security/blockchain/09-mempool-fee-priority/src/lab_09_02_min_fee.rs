//! Lab 09-02 — minimum fee / relay policy gate
//!
//! **WHY:** Nodes refuse dust-fee spam before it enters the mempool. Policy
//! checks fee absolute floor and fee/byte floor independently.
//! **WORKED EXAMPLE:** min_fee=1000, min_density=1; fee=500 → RejectAbsolute;
//! fee=2000 size=3000 → RejectDensity.
//! **HARD MODE:** Wipe; rebuild `relay_accept`.
//! DEFENSIVE LAB — local policy sketch only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeePolicyErr {
    ZeroSize,
    RejectAbsolute { fee: u64, min: u64 },
    RejectDensity { density: u64, min: u64 },
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeePolicy {
    pub min_fee: u64,
    pub min_fee_per_byte: u64,
}

impl FeePolicy {
    pub fn new(min_fee: u64, min_fee_per_byte: u64) -> Self {
        Self {
            min_fee,
            min_fee_per_byte,
        }
    }

    pub fn density(fee: u64, size_bytes: u64) -> Result<u64, FeePolicyErr> {
        if size_bytes == 0 {
            return Err(FeePolicyErr::ZeroSize);
        }
        Ok(fee / size_bytes)
    }

    pub fn accept(&self, fee: u64, size_bytes: u64) -> Result<u64, FeePolicyErr> {
        if fee < self.min_fee {
            return Err(FeePolicyErr::RejectAbsolute {
                fee,
                min: self.min_fee,
            });
        }
        let d = Self::density(fee, size_bytes)?;
        if d < self.min_fee_per_byte {
            return Err(FeePolicyErr::RejectDensity {
                density: d,
                min: self.min_fee_per_byte,
            });
        }
        Ok(d)
    }
}

/// Legacy façade kept for lab filename: absolute min fee check.
pub fn accept_fee(fee: u64, min: u64) -> Result<(), FeePolicyErr> {
    if fee < min {
        Err(FeePolicyErr::RejectAbsolute { fee, min })
    } else {
        Ok(())
    }
}

/// Estimate vsize-style fee needed for a target density floor.
pub fn fee_for_density(size_bytes: u64, density: u64) -> Result<u64, FeePolicyErr> {
    size_bytes
        .checked_mul(density)
        .ok_or(FeePolicyErr::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolute_and_density_gates() {
        let p = FeePolicy::new(1000, 2);
        assert_eq!(
            p.accept(500, 100),
            Err(FeePolicyErr::RejectAbsolute { fee: 500, min: 1000 })
        );
        // fee ok absolute but density 1500/1000 = 1 < 2
        assert_eq!(
            p.accept(1500, 1000),
            Err(FeePolicyErr::RejectDensity {
                density: 1,
                min: 2
            })
        );
        assert_eq!(p.accept(2000, 1000).unwrap(), 2);
    }

    #[test]
    fn zero_size_and_legacy() {
        let p = FeePolicy::new(1, 1);
        assert_eq!(p.accept(10, 0), Err(FeePolicyErr::ZeroSize));
        assert!(accept_fee(2, 1).is_ok());
        assert!(accept_fee(0, 1).is_err());
        assert_eq!(fee_for_density(250, 4).unwrap(), 1000);
    }

    #[test]
    fn multi_case_policy_matrix() {
        let p = FeePolicy::new(100, 5);
        let cases = [
            (100, 20, Ok(5u64)),
            (99, 10, Err(FeePolicyErr::RejectAbsolute { fee: 99, min: 100 })),
            (200, 50, Err(FeePolicyErr::RejectDensity { density: 4, min: 5 })),
            (500, 50, Ok(10)),
        ];
        for (fee, size, expect) in cases {
            assert_eq!(p.accept(fee, size), expect);
        }
    }
}
