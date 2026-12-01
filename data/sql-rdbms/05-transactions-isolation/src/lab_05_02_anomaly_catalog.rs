//! Lab 05-02 — Anomaly catalog
//!
//! **WHY:** ANSI isolation is defined by which anomalies a level must prevent.
//! **WORKED EXAMPLE:** Map anomaly → lowest level that forbids it (sketch).
//! **HARD MODE:** Wipe; rebuild forbidden_at.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    ReadUncommitted,
    ReadCommitted,
    RepeatableRead,
    Serializable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anomaly {
    DirtyRead,
    NonRepeatableRead,
    PhantomRead,
    WriteSkew,
}

/// Lowest isolation that forbids the anomaly (simplified ANSI + write-skew note).
pub fn forbidden_at(a: Anomaly) -> Level {
    match a {
        Anomaly::DirtyRead => Level::ReadCommitted,
        Anomaly::NonRepeatableRead => Level::RepeatableRead,
        Anomaly::PhantomRead => Level::Serializable, // classic ANSI; Postgres RR differs
        Anomaly::WriteSkew => Level::Serializable,
    }
}

pub fn allowed(level: Level, a: Anomaly) -> bool {
    level < forbidden_at(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_forbidden_at_rc() {
        assert_eq!(forbidden_at(Anomaly::DirtyRead), Level::ReadCommitted);
        assert!(allowed(Level::ReadUncommitted, Anomaly::DirtyRead));
        assert!(!allowed(Level::ReadCommitted, Anomaly::DirtyRead));
    }

    #[test]
    fn nonrepeatable_at_rr() {
        assert_eq!(
            forbidden_at(Anomaly::NonRepeatableRead),
            Level::RepeatableRead
        );
        assert!(allowed(Level::ReadCommitted, Anomaly::NonRepeatableRead));
    }

    #[test]
    fn phantom_and_skew_need_serializable() {
        assert_eq!(forbidden_at(Anomaly::PhantomRead), Level::Serializable);
        assert_eq!(forbidden_at(Anomaly::WriteSkew), Level::Serializable);
        assert!(!allowed(Level::Serializable, Anomaly::WriteSkew));
    }
}
