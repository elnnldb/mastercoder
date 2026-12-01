//! Lab 02-01 — Train/val/test ratios in basis points
//!
//! **WHY:** Floating ratios drift; production gates use integer bps that sum to 10000.
//! **WORKED EXAMPLE:** 8000/1000/1000 → ok; 9000/1000/1000 → SumMismatch.
//! **HARD MODE:** Wipe; rebuild SplitRatios + validate_bps.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitRatios {
    pub train_bps: u32,
    pub val_bps: u32,
    pub test_bps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitErr {
    SumMismatch,
    EmptyTrain,
    EmptyTest,
    EmptyAll,
}

pub const BPS_TOTAL: u32 = 10_000;

impl SplitRatios {
    pub fn validate(self) -> Result<(), SplitErr> {
        if self.train_bps == 0 && self.val_bps == 0 && self.test_bps == 0 {
            return Err(SplitErr::EmptyAll);
        }
        if self.train_bps + self.val_bps + self.test_bps != BPS_TOTAL {
            return Err(SplitErr::SumMismatch);
        }
        if self.train_bps == 0 {
            return Err(SplitErr::EmptyTrain);
        }
        if self.test_bps == 0 {
            return Err(SplitErr::EmptyTest);
        }
        Ok(())
    }

    /// Allocate counts for `n` items; remainder goes to train.
    pub fn allocate(&self, n: usize) -> Result<(usize, usize, usize), SplitErr> {
        self.validate()?;
        if n == 0 {
            return Err(SplitErr::EmptyAll);
        }
        let train = (n as u128 * self.train_bps as u128 / BPS_TOTAL as u128) as usize;
        let val = (n as u128 * self.val_bps as u128 / BPS_TOTAL as u128) as usize;
        let test = (n as u128 * self.test_bps as u128 / BPS_TOTAL as u128) as usize;
        let used = train + val + test;
        let train = train + (n - used);
        if train == 0 {
            return Err(SplitErr::EmptyTrain);
        }
        if test == 0 {
            return Err(SplitErr::EmptyTest);
        }
        Ok((train, val, test))
    }
}

/// Legacy float helper used by earlier façades — converts and validates.
pub fn split_ok(train: f64, val: f64, test: f64) -> bool {
    let to_bps = |x: f64| -> u32 { (x * BPS_TOTAL as f64).round() as u32 };
    SplitRatios {
        train_bps: to_bps(train),
        val_bps: to_bps(val),
        test_bps: to_bps(test),
    }
    .validate()
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bps_sum_must_be_10000() {
        let ok = SplitRatios {
            train_bps: 8000,
            val_bps: 1000,
            test_bps: 1000,
        };
        assert!(ok.validate().is_ok());
        assert!(split_ok(0.8, 0.1, 0.1));
        let bad = SplitRatios {
            train_bps: 9000,
            val_bps: 1000,
            test_bps: 1000,
        };
        assert_eq!(bad.validate(), Err(SplitErr::SumMismatch));
        assert!(!split_ok(0.9, 0.1, 0.1));
    }

    #[test]
    fn empty_train_or_test_rejected() {
        assert_eq!(
            SplitRatios {
                train_bps: 0,
                val_bps: 5000,
                test_bps: 5000
            }
            .validate(),
            Err(SplitErr::EmptyTrain)
        );
        assert_eq!(
            SplitRatios {
                train_bps: 9000,
                val_bps: 1000,
                test_bps: 0
            }
            .validate(),
            Err(SplitErr::EmptyTest)
        );
    }

    #[test]
    fn allocate_preserves_n() {
        let r = SplitRatios {
            train_bps: 7000,
            val_bps: 2000,
            test_bps: 1000,
        };
        let (tr, va, te) = r.allocate(10).unwrap();
        assert_eq!(tr + va + te, 10);
        assert!(tr >= 7);
        assert_eq!(r.allocate(0), Err(SplitErr::EmptyAll));
    }
}
