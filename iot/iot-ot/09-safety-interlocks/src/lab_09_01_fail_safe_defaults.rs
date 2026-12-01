//! Lab 09-01 — Fail-safe defaults
//!
//! **WHY:** On fault, actuators go to safe state — usually OFF / de-energize-to-trip.
//! **WORKED EXAMPLE:** healthy passes command; fault forces safe default False.
//! **HARD MODE:** Wipe; contrast fail-secure door locks; teach energize-to-trip hazards.

pub struct FailSafeOutput {
    pub safe_default: bool,
    pub fault: bool,
}

impl FailSafeOutput {
    pub fn new(safe_default: bool) -> Self {
        Self { safe_default, fault: false }
    }
    pub fn apply(&self, command: bool) -> bool {
        if self.fault { self.safe_default } else { command }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fail_safe() {
        let mut o = FailSafeOutput::new(false);
        assert!(o.apply(true));
        o.fault = true;
        assert!(!o.apply(true));
    }
}

