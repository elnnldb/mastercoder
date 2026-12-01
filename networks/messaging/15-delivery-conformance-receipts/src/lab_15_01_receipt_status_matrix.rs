//! Lab 15-01 — Receipt status matrix
//!
//! **WHY:** Interop needs a shared mapping of DLR stats to outcomes.
//! **WORKED EXAMPLE:** Map stat tokens → success/failure/pending.
//! **HARD MODE:** Wipe; rebuild matrix.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Success,
    Failure,
    Pending,
    Unknown,
}

pub fn outcome_for_stat(stat: &str) -> Outcome {
    match stat {
        "DELIVRD" => Outcome::Success,
        "EXPIRED" | "DELETED" | "UNDELIV" | "REJECTD" => Outcome::Failure,
        "ACCEPTD" | "ENROUTE" => Outcome::Pending,
        _ => Outcome::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_covers_common_stats() {
        assert_eq!(outcome_for_stat("DELIVRD"), Outcome::Success);
        assert_eq!(outcome_for_stat("UNDELIV"), Outcome::Failure);
        assert_eq!(outcome_for_stat("ENROUTE"), Outcome::Pending);
        assert_eq!(outcome_for_stat("???"), Outcome::Unknown);
    }
}
