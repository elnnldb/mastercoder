//! Lab 15-02 — Budget assert
//!
//! **WHY:** CI/host tests can assert frame budgets without a GPU.
//! **WORKED EXAMPLE:** Fail when total or section exceeds budget.
//! **HARD MODE:** Wipe; rebuild assert helpers.

use crate::lab_15_01_frame_timer::FrameTimer;

#[derive(Debug, Clone, PartialEq)]
pub enum BudgetError {
    Total { used: f64, budget: f64 },
    Section { name: String, used: f64, budget: f64 },
}

pub fn assert_frame_budget(
    timer: &FrameTimer,
    total_budget_ms: f64,
    section_budgets: &[(&str, f64)],
) -> Result<(), BudgetError> {
    let total = timer.total_ms();
    if total > total_budget_ms + 1e-9 {
        return Err(BudgetError::Total {
            used: total,
            budget: total_budget_ms,
        });
    }
    for (name, budget) in section_budgets {
        let used = timer.get(name);
        if used > *budget + 1e-9 {
            return Err(BudgetError::Section {
                name: (*name).into(),
                used,
                budget: *budget,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_under_budget() {
        let mut t = FrameTimer::default();
        t.record("physics", 4.0);
        t.record("render", 8.0);
        assert!(assert_frame_budget(&t, 16.67, &[("physics", 6.0), ("render", 10.0)]).is_ok());
    }

    #[test]
    fn fails_section() {
        let mut t = FrameTimer::default();
        t.record("physics", 9.0);
        let err = assert_frame_budget(&t, 16.67, &[("physics", 6.0)]).unwrap_err();
        assert!(matches!(err, BudgetError::Section { .. }));
    }
}
