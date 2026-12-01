//! Lab 00-02 — ACID properties
//!
//! **WHY:** ACID is the contract clients assume for transactional stores.
//! **WORKED EXAMPLE:** Map failures to which ACID letter is violated.
//! **HARD MODE:** Wipe; rebuild violated_property.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acid {
    Atomicity,
    Consistency,
    Isolation,
    Durability,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureStory {
    HalfAppliedTransfer,
    CheckConstraintBroken,
    DirtyReadSeesUncommitted,
    PowerLossLosesCommitted,
}

pub fn violated_property(story: FailureStory) -> Acid {
    match story {
        FailureStory::HalfAppliedTransfer => Acid::Atomicity,
        FailureStory::CheckConstraintBroken => Acid::Consistency,
        FailureStory::DirtyReadSeesUncommitted => Acid::Isolation,
        FailureStory::PowerLossLosesCommitted => Acid::Durability,
    }
}

pub fn all_properties() -> [Acid; 4] {
    [Acid::Atomicity, Acid::Consistency, Acid::Isolation, Acid::Durability]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomicity_on_partial_transfer() {
        assert_eq!(
            violated_property(FailureStory::HalfAppliedTransfer),
            Acid::Atomicity
        );
    }

    #[test]
    fn isolation_on_dirty_read() {
        assert_eq!(
            violated_property(FailureStory::DirtyReadSeesUncommitted),
            Acid::Isolation
        );
    }

    #[test]
    fn durability_on_power_loss() {
        assert_eq!(
            violated_property(FailureStory::PowerLossLosesCommitted),
            Acid::Durability
        );
        assert_eq!(all_properties().len(), 4);
        assert_eq!(
            violated_property(FailureStory::CheckConstraintBroken),
            Acid::Consistency
        );
    }
}
