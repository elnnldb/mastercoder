//! Lab 14-02 — Temporary vs durable JMS destination mapping
//!
//! **WHY:** Temporary destinations are connection-scoped; durable survive reconnect.
//! **WORKED EXAMPLE:** Encode durability into broker destination suffix/prefix.
//! **HARD MODE:** Wipe; rebuild.

use crate::lab_14_01_queue_topic_map::{to_broker_destination, JmsDestination, JmsKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    Temporary,
    Durable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedDest {
    pub path: String,
    pub durability: Durability,
}

pub fn map_with_durability(d: &JmsDestination, dur: Durability) -> Option<MappedDest> {
    let base = to_broker_destination(d)?;
    let path = match dur {
        Durability::Temporary => format!("{base}.temp"),
        Durability::Durable => base,
    };
    Some(MappedDest {
        path,
        durability: dur,
    })
}

pub fn is_pubsub(kind: JmsKind) -> bool {
    matches!(kind, JmsKind::Topic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_gets_suffix() {
        let d = JmsDestination {
            kind: JmsKind::Queue,
            name: "reply".into(),
        };
        let m = map_with_durability(&d, Durability::Temporary).unwrap();
        assert_eq!(m.path, "/queue/reply.temp");
        let m = map_with_durability(&d, Durability::Durable).unwrap();
        assert_eq!(m.path, "/queue/reply");
        assert!(is_pubsub(JmsKind::Topic));
    }
}
