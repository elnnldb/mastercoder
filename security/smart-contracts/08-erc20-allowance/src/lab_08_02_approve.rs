//! Lab 08-02 — approve with race-aware set-to-zero-first
//!
//! **WHY:** The ERC-20 approve race: changing N→M without clearing lets a
//! spender race to use both. Optional `require_zero_first` mitigates this.
//! **WORKED EXAMPLE:** approve 5; with policy, approve 9 fails until set 0.
//! **HARD MODE:** Wipe; rebuild approve policy + AllowanceBook integration.

use crate::lab_08_01_allowance::{Addr, AllowErr, AllowanceBook};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApproveErr {
    Allow(AllowErr),
    MustSetToZeroFirst { current: u64 },
    ZeroAddress,
}

#[derive(Debug, Clone)]
pub struct ApprovePolicy {
    pub require_zero_first: bool,
}

impl Default for ApprovePolicy {
    fn default() -> Self {
        Self {
            require_zero_first: false,
        }
    }
}

pub fn approve_with_policy(
    book: &mut AllowanceBook,
    owner: Addr,
    spender: Addr,
    amount: u64,
    policy: &ApprovePolicy,
) -> Result<(), ApproveErr> {
    if owner.0 == 0 || spender.0 == 0 {
        return Err(ApproveErr::ZeroAddress);
    }
    let cur = book.allowance(owner, spender);
    if policy.require_zero_first && cur != 0 && amount != 0 {
        return Err(ApproveErr::MustSetToZeroFirst { current: cur });
    }
    book.set_allowance(owner, spender, amount);
    Ok(())
}

/// Compatibility: direct overwrite (unsafe w.r.t. race — documented).
pub fn approve(allowance: &mut u64, amount: u64) {
    *allowance = amount;
}

pub fn approve_safe(allowance: &mut u64, amount: u64) -> Result<(), ApproveErr> {
    if *allowance != 0 && amount != 0 {
        return Err(ApproveErr::MustSetToZeroFirst { current: *allowance });
    }
    *allowance = amount;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_approve_and_safe_path() {
        let mut a = 0u64;
        approve(&mut a, 9);
        assert_eq!(a, 9);
        assert!(matches!(
            approve_safe(&mut a, 3),
            Err(ApproveErr::MustSetToZeroFirst { current: 9 })
        ));
        approve_safe(&mut a, 0).unwrap();
        approve_safe(&mut a, 3).unwrap();
        assert_eq!(a, 3);
    }

    #[test]
    fn policy_require_zero_first() {
        let mut book = AllowanceBook::new();
        let pol = ApprovePolicy {
            require_zero_first: true,
        };
        approve_with_policy(&mut book, Addr(1), Addr(2), 5, &pol).unwrap();
        assert!(matches!(
            approve_with_policy(&mut book, Addr(1), Addr(2), 9, &pol),
            Err(ApproveErr::MustSetToZeroFirst { .. })
        ));
        approve_with_policy(&mut book, Addr(1), Addr(2), 0, &pol).unwrap();
        approve_with_policy(&mut book, Addr(1), Addr(2), 9, &pol).unwrap();
        assert_eq!(book.allowance(Addr(1), Addr(2)), 9);
        assert!(matches!(
            approve_with_policy(&mut book, Addr(0), Addr(2), 1, &pol),
            Err(ApproveErr::ZeroAddress)
        ));
    }
}
