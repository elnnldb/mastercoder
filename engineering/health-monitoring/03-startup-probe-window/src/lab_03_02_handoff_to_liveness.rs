//! Lab 03-02 — Startup then handoff to liveness
//!
//! **WHY:** After startup succeeds, arm liveness; until then liveness is deferred.
//! **WORKED EXAMPLE:** ProbePhase transitions Startup → Live.
//! **HARD MODE:** Wipe; rebuild handoff state machine.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbePhase {
    Startup,
    Live,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handoff {
    pub phase: ProbePhase,
}

impl Handoff {
    pub fn new() -> Self {
        Self {
            phase: ProbePhase::Startup,
        }
    }

    pub fn on_startup_success(&mut self) {
        self.phase = ProbePhase::Live;
    }

    pub fn liveness_armed(&self) -> bool {
        self.phase == ProbePhase::Live
    }
}

impl Default for Handoff {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_in_startup() {
        let h = Handoff::new();
        assert_eq!(h.phase, ProbePhase::Startup);
        assert!(!h.liveness_armed());
    }

    #[test]
    fn handoff_arms_liveness() {
        let mut h = Handoff::new();
        h.on_startup_success();
        assert!(h.liveness_armed());
        assert_eq!(h.phase, ProbePhase::Live);
    }
}
