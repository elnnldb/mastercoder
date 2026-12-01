//! Lab 05-01 — Read committed vs repeatable read
//!
//! **WHY:** Isolation level changes which concurrent writes a reader may observe.
//! **WORKED EXAMPLE:** Two reads of a key under RC vs RR sketch semantics.
//! **HARD MODE:** Wipe; rebuild second_read.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Isolation {
    ReadCommitted,
    RepeatableRead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    pub first_seen: i64,
}

/// Under RR, second read returns the first-seen value even if committed write landed.
/// Under RC, second read sees the latest committed value.
pub fn second_read(
    level: Isolation,
    snap: Snapshot,
    latest_committed: i64,
) -> i64 {
    match level {
        Isolation::RepeatableRead => snap.first_seen,
        Isolation::ReadCommitted => latest_committed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rr_stable() {
        let snap = Snapshot { first_seen: 10 };
        assert_eq!(
            second_read(Isolation::RepeatableRead, snap, 99),
            10
        );
    }

    #[test]
    fn rc_sees_new() {
        let snap = Snapshot { first_seen: 10 };
        assert_eq!(
            second_read(Isolation::ReadCommitted, snap, 99),
            99
        );
    }

    #[test]
    fn rc_unchanged_if_same() {
        let snap = Snapshot { first_seen: 10 };
        assert_eq!(
            second_read(Isolation::ReadCommitted, snap, 10),
            10
        );
    }
}
