//! Lab 15-02 — Status gate
//!
//! **WHY:** Delivery gates fail closed on timeout or incomplete rollout.
//! **WORKED EXAMPLE:** Gate verdict from progress + deadline.
//! **HARD MODE:** Wipe; rebuild status_gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    Progressing,
    Complete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateVerdict {
    Pass,
    FailTimeout,
    FailIncomplete,
}

pub fn status_gate(
    progress: Progress,
    now_secs: u64,
    deadline_secs: u64,
) -> GateVerdict {
    match progress {
        Progress::Complete => GateVerdict::Pass,
        Progress::Progressing if now_secs > deadline_secs => GateVerdict::FailTimeout,
        Progress::Progressing => GateVerdict::FailIncomplete,
    }
}

pub fn gate_blocks_promote(v: GateVerdict) -> bool {
    !matches!(v, GateVerdict::Pass)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_only_when_complete() {
        assert_eq!(status_gate(Progress::Complete, 100, 50), GateVerdict::Pass);
        assert!(!gate_blocks_promote(GateVerdict::Pass));
    }

    #[test]
    fn timeout_and_incomplete() {
        assert_eq!(
            status_gate(Progress::Progressing, 100, 50),
            GateVerdict::FailTimeout
        );
        assert_eq!(
            status_gate(Progress::Progressing, 40, 50),
            GateVerdict::FailIncomplete
        );
        assert!(gate_blocks_promote(GateVerdict::FailTimeout));
    }
}
