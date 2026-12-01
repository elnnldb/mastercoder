//! Lab 10-01 — Matrix room event type/body sketch
//!
//! **WHY:** Client-server events carry type + content.body for m.room.message.
//! **WORKED EXAMPLE:** Validate JSON-ish field map (no full JSON parser required).
//! **HARD MODE:** Wipe; rebuild.

pub const MAX_BODY: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomEvent {
    pub event_type: String,
    pub body: String,
    pub msgtype: Option<String>,
}

pub fn validate(ev: &RoomEvent) -> bool {
    !ev.event_type.is_empty()
        && ev.body.len() <= MAX_BODY
        && (ev.event_type != "m.room.message"
            || ev.msgtype.as_deref() == Some("m.text")
            || ev.msgtype.as_deref() == Some("m.notice")
            || ev.msgtype.is_some())
}

pub fn is_text_message(ev: &RoomEvent) -> bool {
    ev.event_type == "m.room.message" && ev.msgtype.as_deref() == Some("m.text")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_message_ok() {
        let ev = RoomEvent {
            event_type: "m.room.message".into(),
            body: "hello".into(),
            msgtype: Some("m.text".into()),
        };
        assert!(validate(&ev));
        assert!(is_text_message(&ev));
    }

    #[test]
    fn rejects_oversize_body() {
        let ev = RoomEvent {
            event_type: "m.room.message".into(),
            body: "x".repeat(MAX_BODY + 1),
            msgtype: Some("m.text".into()),
        };
        assert!(!validate(&ev));
    }
}
