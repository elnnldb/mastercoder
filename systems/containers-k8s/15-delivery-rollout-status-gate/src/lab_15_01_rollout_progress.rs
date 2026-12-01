//! Lab 15-01 — Rollout progress
//!
//! **WHY:** Track updated vs desired to know if rollout is still progressing.
//! **WORKED EXAMPLE:** Classify Progressing / Complete from replica counts.
//! **HARD MODE:** Wipe; rebuild progress classification.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RolloutCounts {
    pub desired: u32,
    pub updated: u32,
    pub available: u32,
    pub unavailable: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    Progressing,
    Complete,
}

pub fn classify(c: &RolloutCounts) -> Result<Progress, &'static str> {
    if c.desired == 0 {
        return Err("desired must be > 0");
    }
    if c.updated >= c.desired && c.available >= c.desired && c.unavailable == 0 {
        Ok(Progress::Complete)
    } else {
        Ok(Progress::Progressing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_when_all_updated_available() {
        let c = RolloutCounts {
            desired: 3,
            updated: 3,
            available: 3,
            unavailable: 0,
        };
        assert_eq!(classify(&c).unwrap(), Progress::Complete);
    }

    #[test]
    fn progressing_otherwise() {
        let c = RolloutCounts {
            desired: 3,
            updated: 2,
            available: 2,
            unavailable: 1,
        };
        assert_eq!(classify(&c).unwrap(), Progress::Progressing);
    }
}
