//! Lab 09-01 — Target + window
//!
//! **WHY:** An SLO binds an SLI to a numeric target over a window.
//! **WORKED EXAMPLE:** SloObjective struct.
//! **HARD MODE:** Wipe; rebuild objective type.

#[derive(Debug, Clone, PartialEq)]
pub struct SloObjective {
    pub name: String,
    pub target: f64,
    pub window_secs: u64,
}

pub fn valid_objective(obj: &SloObjective) -> bool {
    obj.target > 0.0 && obj.target <= 1.0 && obj.window_secs > 0 && !obj.name.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid() {
        let o = SloObjective {
            name: "api_availability".into(),
            target: 0.999,
            window_secs: 30 * 24 * 3600,
        };
        assert!(valid_objective(&o));
    }

    #[test]
    fn rejects_bad_target() {
        let o = SloObjective {
            name: "x".into(),
            target: 1.5,
            window_secs: 60,
        };
        assert!(!valid_objective(&o));
    }
}
