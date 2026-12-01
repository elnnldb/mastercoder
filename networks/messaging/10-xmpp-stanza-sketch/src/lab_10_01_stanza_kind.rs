//! Lab 10-01 — XMPP stanza kind classify
//!
//! **WHY:** RFC 6120/6121 core traffic is message / presence / iq.
//! **WORKED EXAMPLE:** Classify opening tag name.
//! **HARD MODE:** Wipe; rebuild classifier.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StanzaKind {
    Message,
    Presence,
    Iq,
}

pub fn classify_stanza(tag: &str) -> Option<StanzaKind> {
    match tag {
        "message" => Some(StanzaKind::Message),
        "presence" => Some(StanzaKind::Presence),
        "iq" => Some(StanzaKind::Iq),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_three_kinds() {
        assert_eq!(classify_stanza("message"), Some(StanzaKind::Message));
        assert_eq!(classify_stanza("presence"), Some(StanzaKind::Presence));
        assert_eq!(classify_stanza("iq"), Some(StanzaKind::Iq));
        assert!(classify_stanza("stream").is_none());
    }
}
