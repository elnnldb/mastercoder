//! Lab 12-02 — Choose delivery semantics
//!
//! **WHY:** Teams confuse transport guarantees with business exactly-once.
//! **WORKED EXAMPLE:** Matrix over retry, idempotency key, and outbox dedupe.
//! **HARD MODE:** Wipe; rebuild choose + label helper.
//! Host façade — semantics labeling for API design reviews.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Semantics {
    AtMostOnce,
    AtLeastOnce,
    ExactlyOnceApp,
}

pub fn choose(retry: bool, idem_key: bool, outbox_dedupe: bool) -> Semantics {
    if outbox_dedupe && idem_key {
        Semantics::ExactlyOnceApp
    } else if retry && idem_key {
        Semantics::AtLeastOnce
    } else {
        Semantics::AtMostOnce
    }
}

pub fn label(s: Semantics) -> &'static str {
    match s {
        Semantics::AtMostOnce => "at-most-once",
        Semantics::AtLeastOnce => "at-least-once",
        Semantics::ExactlyOnceApp => "exactly-once-app",
    }
}

/// Retries without an idempotency key are unsafe for effectful methods.
pub fn unsafe_retry(retry: bool, idem_key: bool) -> bool {
    retry && !idem_key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix() {
        assert_eq!(choose(false, false, false), Semantics::AtMostOnce);
        assert_eq!(choose(true, true, false), Semantics::AtLeastOnce);
        assert_eq!(choose(true, true, true), Semantics::ExactlyOnceApp);
        // outbox without idem key does not claim exactly-once
        assert_eq!(choose(true, false, true), Semantics::AtMostOnce);
    }

    #[test]
    fn labels_and_unsafe() {
        assert_eq!(label(Semantics::AtLeastOnce), "at-least-once");
        assert!(unsafe_retry(true, false));
        assert!(!unsafe_retry(true, true));
        assert!(!unsafe_retry(false, false));
    }
}
