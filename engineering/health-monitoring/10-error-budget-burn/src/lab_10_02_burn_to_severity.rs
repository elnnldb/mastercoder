//! Lab 10-02 — Burn → alert severity
//!
//! **WHY:** Fast burn pages; slower burn tickets.
//! **WORKED EXAMPLE:** Map burn rate to Critical / Warning / Ok.
//! **HARD MODE:** Wipe; rebuild severity_from_burn.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Ok,
    Warning,
    Critical,
}

/// Sketch thresholds inspired by multi-window burn practice (not product lock-in).
pub fn severity_from_burn(burn: f64) -> Severity {
    if burn >= 14.4 {
        Severity::Critical
    } else if burn >= 6.0 {
        Severity::Warning
    } else {
        Severity::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_on_fast_burn() {
        assert_eq!(severity_from_burn(15.0), Severity::Critical);
    }

    #[test]
    fn tickets_on_medium_burn() {
        assert_eq!(severity_from_burn(7.0), Severity::Warning);
    }

    #[test]
    fn ok_when_slow() {
        assert_eq!(severity_from_burn(1.0), Severity::Ok);
    }
}
