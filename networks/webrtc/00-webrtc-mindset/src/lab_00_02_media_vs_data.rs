//! Lab 00-02 — media vs data
//!
//! **WHY:** Media tracks and data channels are different planes.
//! **WORKED EXAMPLE:** Classify channel kinds.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelKind {
    Audio,
    Video,
    Data,
}

pub fn is_media(k: ChannelKind) -> bool {
    matches!(k, ChannelKind::Audio | ChannelKind::Video)
}

pub fn is_data(k: ChannelKind) -> bool {
    k == ChannelKind::Data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify() {
        assert!(is_media(ChannelKind::Audio));
        assert!(is_media(ChannelKind::Video));
        assert!(!is_media(ChannelKind::Data));
        assert!(is_data(ChannelKind::Data));
    }
}

