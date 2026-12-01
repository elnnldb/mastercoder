//! Lab 11-01 — Expr threshold
//!
//! **WHY:** Alerts fire when a numeric expr crosses a threshold.
//! **WORKED EXAMPLE:** Eval comparison ops against a value.
//! **HARD MODE:** Wipe; rebuild eval_threshold.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Gt,
    Ge,
    Lt,
    Le,
}

pub fn eval_threshold(value: f64, op: Cmp, threshold: f64) -> bool {
    match op {
        Cmp::Gt => value > threshold,
        Cmp::Ge => value >= threshold,
        Cmp::Lt => value < threshold,
        Cmp::Le => value <= threshold,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gt_fires() {
        assert!(eval_threshold(0.05, Cmp::Gt, 0.01));
        assert!(!eval_threshold(0.01, Cmp::Gt, 0.01));
    }

    #[test]
    fn le_fires() {
        assert!(eval_threshold(0.99, Cmp::Le, 0.999));
    }
}
