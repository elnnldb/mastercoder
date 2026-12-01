//! Lab 10-01 — Burn rate
//!
//! **WHY:** Burn rate tells how fast the error budget is consumed.
//! **WORKED EXAMPLE:** burn = error_rate / budget where budget = 1 - target.
//! **HARD MODE:** Wipe; rebuild burn_rate.

pub fn error_budget(target: f64) -> f64 {
    1.0 - target
}

pub fn burn_rate(error_rate: f64, target: f64) -> Option<f64> {
    let budget = error_budget(target);
    if budget <= 0.0 {
        None
    } else {
        Some(error_rate / budget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_from_target() {
        assert!((error_budget(0.999) - 0.001).abs() < 1e-12);
    }

    #[test]
    fn burn_one_means_exact_pace() {
        // error_rate == budget → burn 1.0
        let b = burn_rate(0.001, 0.999).unwrap();
        assert!((b - 1.0).abs() < 1e-9);
    }
}
