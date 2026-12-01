//! Lab 02-02 — ice priority
//!
//! **WHY:** Higher priority candidates are preferred during gathering.
//! **WORKED EXAMPLE:** Sort by priority descending.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_02_01_ice_foundation::IceCandidate;

pub fn sort_by_priority(mut cs: Vec<IceCandidate>) -> Vec<IceCandidate> {
    cs.sort_by(|a, b| b.priority.cmp(&a.priority));
    cs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(p: u32) -> IceCandidate {
        IceCandidate {
            foundation: "f".into(),
            component: 1,
            priority: p,
            ip: "0.0.0.0".into(),
            port: 9,
        }
    }

    #[test]
    fn highest_first() {
        let s = sort_by_priority(vec![cand(10), cand(100), cand(50)]);
        assert_eq!(s[0].priority, 100);
        assert_eq!(s[2].priority, 10);
    }
}

