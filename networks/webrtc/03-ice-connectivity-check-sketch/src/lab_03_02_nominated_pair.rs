//! Lab 03-02 — nominated pair
//!
//! **WHY:** Controlling agent nominates a succeeded pair for media.
//! **WORKED EXAMPLE:** Select nominated pair.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_03_01_check_pair::{CheckPair, CheckState};

pub fn nominate(pairs: &[CheckPair]) -> Option<&CheckPair> {
    pairs.iter().find(|p| p.state == CheckState::Succeeded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_succeeded() {
        let pairs = vec![
            CheckPair {
                local: "a".into(),
                remote: "b".into(),
                state: CheckState::Failed,
            },
            CheckPair {
                local: "c".into(),
                remote: "d".into(),
                state: CheckState::Succeeded,
            },
        ];
        let n = nominate(&pairs).unwrap();
        assert_eq!(n.local, "c");
    }
}

