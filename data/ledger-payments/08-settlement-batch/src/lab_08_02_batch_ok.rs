//! Lab 08-02 — settlement batch balance / nonempty validation
//!
//! **WHY:** A settlement batch must be nonempty, all amounts positive, and
//! debits to the settlement account must equal credits to merchant accounts.
//! **WORKED EXAMPLE:** intents [100,50] with settlement credit 150 → Ok;
//! credit 140 → Unbalanced; empty → Empty.
//! **HARD MODE:** Wipe; rebuild `validate_batch`.
//! NO PAN / card data — amounts and currency codes only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchOkErr {
    Empty,
    NonPositive { index: usize, amount: i64 },
    Unbalanced { debit: i64, credit: i64 },
    MixedSign,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchLine {
    pub label: String,
    pub amount_minor: i64,
}

/// Legacy façade.
pub fn batch_ok(items: &[i64]) -> bool {
    !items.is_empty() && items.iter().all(|x| *x > 0)
}

pub fn validate_amounts(items: &[i64]) -> Result<i64, BatchOkErr> {
    if items.is_empty() {
        return Err(BatchOkErr::Empty);
    }
    let mut sum = 0i64;
    for (i, &a) in items.iter().enumerate() {
        if a <= 0 {
            return Err(BatchOkErr::NonPositive { index: i, amount: a });
        }
        sum = sum.saturating_add(a);
    }
    Ok(sum)
}

/// Debit legs (settlement outflow) must equal credit legs (merchant inflow).
pub fn validate_batch(debits: &[BatchLine], credits: &[BatchLine]) -> Result<i64, BatchOkErr> {
    if debits.is_empty() && credits.is_empty() {
        return Err(BatchOkErr::Empty);
    }
    let mut d_sum = 0i64;
    for (i, l) in debits.iter().enumerate() {
        if l.amount_minor <= 0 {
            return Err(BatchOkErr::NonPositive {
                index: i,
                amount: l.amount_minor,
            });
        }
        d_sum = d_sum.saturating_add(l.amount_minor);
    }
    let mut c_sum = 0i64;
    for (i, l) in credits.iter().enumerate() {
        if l.amount_minor <= 0 {
            return Err(BatchOkErr::NonPositive {
                index: i,
                amount: l.amount_minor,
            });
        }
        c_sum = c_sum.saturating_add(l.amount_minor);
    }
    if d_sum != c_sum {
        return Err(BatchOkErr::Unbalanced {
            debit: d_sum,
            credit: c_sum,
        });
    }
    Ok(d_sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(label: &str, amt: i64) -> BatchLine {
        BatchLine {
            label: label.into(),
            amount_minor: amt,
        }
    }

    #[test]
    fn legacy_and_amount_validation() {
        assert!(batch_ok(&[1, 2]));
        assert!(!batch_ok(&[]));
        assert!(!batch_ok(&[1, 0]));
        assert_eq!(validate_amounts(&[10, 20]).unwrap(), 30);
        assert_eq!(
            validate_amounts(&[5, -1]),
            Err(BatchOkErr::NonPositive {
                index: 1,
                amount: -1
            })
        );
    }

    #[test]
    fn balanced_batch_ok() {
        let d = vec![line("settle", 150)];
        let c = vec![line("m1", 100), line("m2", 50)];
        assert_eq!(validate_batch(&d, &c).unwrap(), 150);
    }

    #[test]
    fn unbalanced_and_empty() {
        let d = vec![line("settle", 140)];
        let c = vec![line("m1", 100), line("m2", 50)];
        assert_eq!(
            validate_batch(&d, &c),
            Err(BatchOkErr::Unbalanced {
                debit: 140,
                credit: 150
            })
        );
        assert_eq!(validate_batch(&[], &[]), Err(BatchOkErr::Empty));
    }
}
