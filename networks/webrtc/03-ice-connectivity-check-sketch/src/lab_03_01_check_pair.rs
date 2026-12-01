//! Lab 03-01 — check pair
//!
//! **WHY:** Connectivity checks probe local/remote candidate pairs.
//! **WORKED EXAMPLE:** Model a check pair state.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckState {
    Waiting,
    InProgress,
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckPair {
    pub local: String,
    pub remote: String,
    pub state: CheckState,
}

pub fn start_check(p: &mut CheckPair) {
    p.state = CheckState::InProgress;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts() {
        let mut p = CheckPair {
            local: "L".into(),
            remote: "R".into(),
            state: CheckState::Waiting,
        };
        start_check(&mut p);
        assert_eq!(p.state, CheckState::InProgress);
    }
}

