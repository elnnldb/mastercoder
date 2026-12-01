//! Lab 14-01 — Reject huge SIZE constraints (defensive codegen)
//!
//! **WHY:** Attacker/schema SIZE(0..2^40) must not cause unbounded stack/heap in generated code.
//! **WORKED EXAMPLE:** max > MAX_SIZE → Err; within cap → Ok.
//! **HARD MODE:** Rebuild gate; document MAX_SIZE choice.

pub const MAX_SIZE: usize = 1_048_576; // 1 MiB teaching cap

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SizeConstraint {
    pub min: usize,
    pub max: usize,
}

pub fn accept_size(c: SizeConstraint) -> Result<SizeConstraint, String> {
    if c.min > c.max {
        return Err("inverted SIZE".into());
    }
    if c.max > MAX_SIZE {
        return Err(format!("SIZE max {} exceeds cap {}", c.max, MAX_SIZE));
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_reasonable() {
        assert!(accept_size(SizeConstraint { min: 0, max: 1024 }).is_ok());
    }

    #[test]
    fn rejects_huge() {
        let err = accept_size(SizeConstraint {
            min: 0,
            max: MAX_SIZE + 1,
        })
        .unwrap_err();
        assert!(err.contains("exceeds cap"));
    }
}
