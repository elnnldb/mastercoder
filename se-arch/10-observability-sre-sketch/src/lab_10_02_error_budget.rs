//! Lab 10-02 — Error budget
//!
//! **WHY:** Burn rate drives freeze vs ship. Budget = 1 - SLO.
//! **WORKED EXAMPLE:** 99.9% SLO → 0.1% budget; consume and check remaining.
//! **HARD MODE:** blank and rebuild.

pub fn error_budget(slo_target: f64) -> Result<f64, &'static str> {
    if !(slo_target > 0.0 && slo_target <= 1.0) {
        return Err("slo");
    }
    Ok(1.0 - slo_target)
}

pub fn remaining_budget(slo_target: f64, fail_ratio: f64) -> Result<f64, &'static str> {
    Ok(error_budget(slo_target)? - fail_ratio)
}

pub fn freeze_releases(slo_target: f64, fail_ratio: f64) -> bool {
    remaining_budget(slo_target, fail_ratio).map(|r| r <= 0.0).unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget() {
        assert!((error_budget(0.999).unwrap() - 0.001).abs() < 1e-12);
        assert!(remaining_budget(0.999, 0.0004).unwrap() > 0.0);
        assert!(freeze_releases(0.999, 0.0015));
    }
}
