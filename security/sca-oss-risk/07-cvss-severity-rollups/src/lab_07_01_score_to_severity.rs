//! Lab 07-01 — Score → severity
//!
//! **WHY:** Dashboards and gates speak bands, not raw floats.
//! **WORKED EXAMPLE:** CVSS-like bands → None/Low/Medium/High/Critical.
//! **HARD MODE:** Wipe; rebuild Severity + from_score.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    None = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

pub fn from_score(score: f64) -> Severity {
    if score <= 0.0 {
        Severity::None
    } else if score < 4.0 {
        Severity::Low
    } else if score < 7.0 {
        Severity::Medium
    } else if score < 9.0 {
        Severity::High
    } else {
        Severity::Critical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands() {
        assert_eq!(from_score(0.0), Severity::None);
        assert_eq!(from_score(3.9), Severity::Low);
        assert_eq!(from_score(4.0), Severity::Medium);
        assert_eq!(from_score(7.5), Severity::High);
        assert_eq!(from_score(9.0), Severity::Critical);
    }
}
