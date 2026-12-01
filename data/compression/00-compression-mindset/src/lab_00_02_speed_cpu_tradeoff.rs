//! Lab 00-02 — Speed / CPU tradeoff sketch
//!
//! Model: higher "effort" improves ratio but costs CPU units.

#[derive(Clone, Copy, Debug)]
pub struct Tradeoff {
    pub effort: u8, // 1..=9
}

pub fn estimate_ratio(t: Tradeoff) -> f64 {
    let e = t.effort.clamp(1, 9) as f64;
    1.2 + e * 0.35
}

pub fn estimate_cpu(t: Tradeoff) -> f64 {
    let e = t.effort.clamp(1, 9) as f64;
    e * e // quadratic cost sketch
}

/// Prefer higher effort only if ratio gain per CPU is above threshold.
pub fn worth_upgrade(from: Tradeoff, to: Tradeoff, min_gain_per_cpu: f64) -> bool {
    let dr = estimate_ratio(to) - estimate_ratio(from);
    let dc = estimate_cpu(to) - estimate_cpu(from);
    if dc <= 0.0 {
        return dr > 0.0;
    }
    (dr / dc) >= min_gain_per_cpu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effort_improves_ratio_costs_cpu() {
        let a = Tradeoff { effort: 1 };
        let b = Tradeoff { effort: 5 };
        assert!(estimate_ratio(b) > estimate_ratio(a));
        assert!(estimate_cpu(b) > estimate_cpu(a));
        assert!(worth_upgrade(a, b, 0.01));
        assert!(!worth_upgrade(a, b, 10.0));
    }
}
