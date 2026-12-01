//! Lab 10-01 — sfu forward
//!
//! **WHY:** SFU forwards packets to subscribers (no mix).
//! **WORKED EXAMPLE:** Decide forward targets by room membership.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForwardDecision {
    pub targets: Vec<String>,
}

pub fn forward_targets(publisher: &str, subscribers: &[String]) -> ForwardDecision {
    ForwardDecision {
        targets: subscribers
            .iter()
            .filter(|s| *s != publisher)
            .cloned()
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_publisher() {
        let subs = vec!["a".into(), "b".into(), "c".into()];
        let d = forward_targets("b", &subs);
        assert_eq!(d.targets, vec!["a".to_string(), "c".to_string()]);
    }
}

