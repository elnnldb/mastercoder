//! Lab 09-02 — wipe gate
//!
//! **WHY:** Start job only after workspace wipe.
//! **WORKED EXAMPLE:** Wipe then gate on clean.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_09_01_workspace_dirty::{is_dirty, Workspace};

pub fn wipe(ws: &mut Workspace) {
    ws.files.clear();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunnerGate {
    Ready,
    BlockDirty,
}

pub fn runner_start_gate(ws: &Workspace) -> RunnerGate {
    if is_dirty(ws) {
        RunnerGate::BlockDirty
    } else {
        RunnerGate::Ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wipe_then_ready() {
        let mut ws = Workspace {
            files: vec!["old".into()],
        };
        assert_eq!(runner_start_gate(&ws), RunnerGate::BlockDirty);
        wipe(&mut ws);
        assert_eq!(runner_start_gate(&ws), RunnerGate::Ready);
    }
}

