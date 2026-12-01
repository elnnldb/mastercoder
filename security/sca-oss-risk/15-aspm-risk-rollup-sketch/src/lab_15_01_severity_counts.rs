//! Lab 15-01 — Severity counts
//!
//! **WHY:** ASPM rollups start from per-severity finding tallies.
//! **WORKED EXAMPLE:** Count Critical/High/Medium/Low in a finding list.
//! **HARD MODE:** Wipe; rebuild SeverityCounts + tally.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SeverityCounts {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
}

pub fn tally(findings: &[Band]) -> SeverityCounts {
    let mut c = SeverityCounts::default();
    for f in findings {
        match f {
            Band::Critical => c.critical += 1,
            Band::High => c.high += 1,
            Band::Medium => c.medium += 1,
            Band::Low => c.low += 1,
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tallies() {
        let c = tally(&[Band::Critical, Band::High, Band::High, Band::Low]);
        assert_eq!(c.critical, 1);
        assert_eq!(c.high, 2);
        assert_eq!(c.low, 1);
        assert_eq!(c.medium, 0);
    }
}
