//! Lab 01-02 — non-negative exclusive debit/credit amounts
//!
//! **WHY:** Amounts in minor units must be ≥ 0. A line must be debit *or*
//! credit (or zero filler), never both. Negatives encode sign errors that
//! masquerade as balanced posts.
//! **WORKED EXAMPLE:** debit=10 credit=0 ok; debit=-1 rejected; both sides
//! set rejected even when sums match elsewhere.
//! **HARD MODE:** Wipe; rebuild `normalize_leg` + batch validate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmountLeg {
    pub account: String,
    pub debit: i64,
    pub credit: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmountErr {
    NegativeDebit,
    NegativeCredit,
    BothSidesNonZero,
    ZeroZeroUseless,
    EmptyAccount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedLeg {
    pub account: String,
    pub side: Side,
    pub amount: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Debit,
    Credit,
}

pub fn normalize_leg(leg: &AmountLeg) -> Result<NormalizedLeg, AmountErr> {
    if leg.account.trim().is_empty() {
        return Err(AmountErr::EmptyAccount);
    }
    if leg.debit < 0 {
        return Err(AmountErr::NegativeDebit);
    }
    if leg.credit < 0 {
        return Err(AmountErr::NegativeCredit);
    }
    match (leg.debit, leg.credit) {
        (0, 0) => Err(AmountErr::ZeroZeroUseless),
        (d, 0) => Ok(NormalizedLeg {
            account: leg.account.clone(),
            side: Side::Debit,
            amount: d,
        }),
        (0, c) => Ok(NormalizedLeg {
            account: leg.account.clone(),
            side: Side::Credit,
            amount: c,
        }),
        (_, _) => Err(AmountErr::BothSidesNonZero),
    }
}

pub fn validate_amounts(legs: &[AmountLeg]) -> Result<Vec<NormalizedLeg>, AmountErr> {
    let mut out = Vec::with_capacity(legs.len());
    for leg in legs {
        out.push(normalize_leg(leg)?);
    }
    Ok(out)
}

/// Sum of debit amounts must equal sum of credit amounts after normalization.
pub fn amounts_balance(legs: &[AmountLeg]) -> Result<bool, AmountErr> {
    let norm = validate_amounts(legs)?;
    let mut d: i64 = 0;
    let mut c: i64 = 0;
    for n in &norm {
        match n.side {
            Side::Debit => d += n.amount,
            Side::Credit => c += n.amount,
        }
    }
    Ok(d == c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leg(a: &str, d: i64, c: i64) -> AmountLeg {
        AmountLeg {
            account: a.into(),
            debit: d,
            credit: c,
        }
    }

    #[test]
    fn normalizes_exclusive_sides() {
        let n = normalize_leg(&leg("cash", 42, 0)).unwrap();
        assert_eq!(n.side, Side::Debit);
        assert_eq!(n.amount, 42);
        let n2 = normalize_leg(&leg("rev", 0, 42)).unwrap();
        assert_eq!(n2.side, Side::Credit);
    }

    #[test]
    fn rejects_negative_and_both_sides() {
        assert!(matches!(
            normalize_leg(&leg("x", -1, 0)),
            Err(AmountErr::NegativeDebit)
        ));
        assert!(matches!(
            normalize_leg(&leg("x", 5, 5)),
            Err(AmountErr::BothSidesNonZero)
        ));
        assert!(matches!(
            normalize_leg(&leg("x", 0, 0)),
            Err(AmountErr::ZeroZeroUseless)
        ));
    }

    #[test]
    fn batch_balance_check() {
        assert!(amounts_balance(&[leg("a", 10, 0), leg("b", 0, 10)]).unwrap());
        assert!(!amounts_balance(&[leg("a", 10, 0), leg("b", 0, 9)]).unwrap());
    }
}
