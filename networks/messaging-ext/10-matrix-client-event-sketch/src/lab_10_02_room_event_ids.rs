//! Lab 10-02 — Matrix room_id / event_id sketch
//!
//! **WHY:** Events are addressed by room_id and event_id opaque strings.
//! **WORKED EXAMPLE:** Shape-check ids (`!room:server`, `$event`); fail-closed.
//! **HARD MODE:** Wipe; rebuild.

pub const MAX_ID: usize = 128;

pub fn valid_room_id(id: &str) -> bool {
    id.len() <= MAX_ID
        && id.starts_with('!')
        && id.contains(':')
        && !id[1..].contains('!')
}

pub fn valid_event_id(id: &str) -> bool {
    id.len() <= MAX_ID && id.starts_with('$') && id.len() > 1
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRef {
    pub room_id: String,
    pub event_id: String,
}

pub fn ref_ok(r: &EventRef) -> bool {
    valid_room_id(&r.room_id) && valid_event_id(&r.event_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_shaped_ids() {
        assert!(valid_room_id("!abc:example.org"));
        assert!(valid_event_id("$eventid:example.org"));
        assert!(ref_ok(&EventRef {
            room_id: "!abc:example.org".into(),
            event_id: "$eid".into(),
        }));
    }

    #[test]
    fn rejects_bad_shapes() {
        assert!(!valid_room_id("abc:example.org"));
        assert!(!valid_event_id("event"));
        assert!(!valid_room_id(&format!("!{}", "x".repeat(MAX_ID))));
    }
}
