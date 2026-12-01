//! Lab 00-01 — Lossy vs lossless
//!
//! **WHY:** Parsers that “helpfully” drop bytes create silent data loss.
//! **WORKED EXAMPLE:** Classify policies; lossless keeps exact accepted input.
//! **HARD MODE:** Wipe; rebuild classification.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    LosslessExact,
    LossyTruncate,
    RejectOverflow,
    NeedMore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    AcceptExact,
    AcceptTruncated,
    Reject,
    NeedMoreData,
}

pub fn apply(policy: Policy, input_len: usize, cap: usize) -> Outcome {
    match policy {
        Policy::NeedMore if input_len < cap => Outcome::NeedMoreData,
        Policy::NeedMore => Outcome::AcceptExact,
        Policy::LosslessExact if input_len <= cap => Outcome::AcceptExact,
        Policy::LosslessExact => Outcome::Reject,
        Policy::RejectOverflow if input_len <= cap => Outcome::AcceptExact,
        Policy::RejectOverflow => Outcome::Reject,
        Policy::LossyTruncate if input_len <= cap => Outcome::AcceptExact,
        Policy::LossyTruncate => Outcome::AcceptTruncated,
    }
}

pub fn is_lossless(outcome: Outcome) -> bool {
    matches!(outcome, Outcome::AcceptExact | Outcome::Reject | Outcome::NeedMoreData)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lossless_rejects_overflow() {
        assert_eq!(apply(Policy::LosslessExact, 10, 8), Outcome::Reject);
        assert!(is_lossless(Outcome::Reject));
    }

    #[test]
    fn lossy_truncates() {
        assert_eq!(apply(Policy::LossyTruncate, 10, 8), Outcome::AcceptTruncated);
        assert!(!is_lossless(Outcome::AcceptTruncated));
    }

    #[test]
    fn need_more_is_not_loss() {
        assert_eq!(apply(Policy::NeedMore, 3, 8), Outcome::NeedMoreData);
        assert!(is_lossless(Outcome::NeedMoreData));
    }
}
