//! Lab 01-02 — Finding severity score
//!
//! **WHY:** Triage needs consistent severity from impact × likelihood.
//! **WORKED EXAMPLE:** high impact + high likelihood → critical.
//! **HARD MODE:** Rebuild scoring matrix blind.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Level { Low = 1, Medium = 2, High = 3, Critical = 4 }

pub fn severity(impact: Level, likelihood: Level) -> Level {
    if impact >= Level::High && likelihood >= Level::High {
        return Level::Critical;
    }
    if (impact == Level::Critical || likelihood == Level::Critical)
        && impact.min(likelihood) >= Level::Medium
    {
        return Level::Critical;
    }
    let score = (impact as u8) * (likelihood as u8);
    if score >= 6 {
        Level::High
    } else if score >= 2 {
        Level::Medium
    } else {
        Level::Low
    }
}

pub fn blocks_release(sev: Level) -> bool {
    sev >= Level::High
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical() {
        assert_eq!(severity(Level::High, Level::High), Level::Critical);
        assert_eq!(severity(Level::Critical, Level::Medium), Level::Critical);
    }

    #[test]
    fn medium_and_gate() {
        assert_eq!(severity(Level::Medium, Level::Low), Level::Medium);
        assert!(blocks_release(Level::High));
        assert!(!blocks_release(Level::Medium));
    }
}
