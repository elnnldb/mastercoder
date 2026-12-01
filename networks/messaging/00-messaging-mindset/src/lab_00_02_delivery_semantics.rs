//! Lab 00-02 — Delivery semantics sketch
//!
//! **WHY:** At-most-once / at-least-once / exactly-once drive retry + dedup design.
//! **WORKED EXAMPLE:** Map QoS/retry knobs to semantic class.
//! **HARD MODE:** Wipe; rebuild semantic classifier.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Semantics {
    AtMostOnce,
    AtLeastOnce,
    ExactlyOnceSketch,
}

pub fn classify(retry: bool, dedup: bool) -> Semantics {
    match (retry, dedup) {
        (false, _) => Semantics::AtMostOnce,
        (true, false) => Semantics::AtLeastOnce,
        (true, true) => Semantics::ExactlyOnceSketch,
    }
}

pub fn may_duplicate(sem: Semantics) -> bool {
    matches!(sem, Semantics::AtLeastOnce)
}

pub fn may_lose(sem: Semantics) -> bool {
    matches!(sem, Semantics::AtMostOnce)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_retry_is_at_most_once() {
        assert_eq!(classify(false, false), Semantics::AtMostOnce);
        assert!(may_lose(Semantics::AtMostOnce));
    }

    #[test]
    fn retry_without_dedup_is_at_least_once() {
        assert_eq!(classify(true, false), Semantics::AtLeastOnce);
        assert!(may_duplicate(Semantics::AtLeastOnce));
    }

    #[test]
    fn retry_plus_dedup_is_exactly_once_sketch() {
        assert_eq!(classify(true, true), Semantics::ExactlyOnceSketch);
        assert!(!may_duplicate(Semantics::ExactlyOnceSketch));
        assert!(!may_lose(Semantics::ExactlyOnceSketch));
    }
}
