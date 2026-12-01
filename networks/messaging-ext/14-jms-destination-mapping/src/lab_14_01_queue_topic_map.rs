//! Lab 14-01 — JMS queue/topic → broker destination
//!
//! **WHY:** JMS abstracts Queue vs Topic; brokers bind them to concrete destinations.
//! **WORKED EXAMPLE:** Map abstract name + kind → broker path.
//! **HARD MODE:** Wipe; rebuild conceptual mapping.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JmsKind {
    Queue,
    Topic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JmsDestination {
    pub kind: JmsKind,
    pub name: String,
}

pub fn to_broker_destination(d: &JmsDestination) -> Option<String> {
    if d.name.is_empty() || d.name.contains('/') || d.name.contains(' ') {
        return None;
    }
    Some(match d.kind {
        JmsKind::Queue => format!("/queue/{}", d.name),
        JmsKind::Topic => format!("/topic/{}", d.name),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_queue_and_topic() {
        assert_eq!(
            to_broker_destination(&JmsDestination {
                kind: JmsKind::Queue,
                name: "orders".into()
            })
            .as_deref(),
            Some("/queue/orders")
        );
        assert_eq!(
            to_broker_destination(&JmsDestination {
                kind: JmsKind::Topic,
                name: "alerts".into()
            })
            .as_deref(),
            Some("/topic/alerts")
        );
    }

    #[test]
    fn rejects_bad_names() {
        assert!(to_broker_destination(&JmsDestination {
            kind: JmsKind::Queue,
            name: "a/b".into()
        })
        .is_none());
    }
}
