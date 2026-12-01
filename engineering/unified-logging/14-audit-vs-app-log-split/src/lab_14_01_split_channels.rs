//! Lab 14-01 — Split channels
//!
//! **WHY:** Audit and app have different retention/integrity needs.
//! **WORKED EXAMPLE:** Classify Audit vs App.
//! **HARD MODE:** Wipe; rebuild classify.
//! **FIDELITY:** Channel split teaching sketch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    App,
    Audit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    DebugTrace,
    RequestHandled,
    AuthLogin,
    PermissionDenied,
    ConfigChanged,
}

pub fn classify(kind: EventKind) -> Channel {
    match kind {
        EventKind::DebugTrace | EventKind::RequestHandled => Channel::App,
        EventKind::AuthLogin | EventKind::PermissionDenied | EventKind::ConfigChanged => {
            Channel::Audit
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_audit_from_app() {
        assert_eq!(classify(EventKind::DebugTrace), Channel::App);
        assert_eq!(classify(EventKind::AuthLogin), Channel::Audit);
        assert_eq!(classify(EventKind::ConfigChanged), Channel::Audit);
    }
}
