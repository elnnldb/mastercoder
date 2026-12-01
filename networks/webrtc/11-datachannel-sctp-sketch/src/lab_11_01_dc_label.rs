//! Lab 11-01 — dc label
//!
//! **WHY:** DataChannels are named by label over SCTP.
//! **WORKED EXAMPLE:** Validate non-empty label.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataChannel {
    pub label: String,
    pub ordered: bool,
}

pub fn valid_label(label: &str) -> bool {
    !label.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label() {
        assert!(valid_label("chat"));
        assert!(!valid_label(""));
    }
}

