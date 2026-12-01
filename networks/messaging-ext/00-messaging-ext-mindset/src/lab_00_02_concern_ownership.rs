//! Lab 00-02 — Concern ownership across families
//!
//! **WHY:** Size caps, addressing, and session state sit in different layers per family.
//! **WORKED EXAMPLE:** owns(family, concern) truth table.
//! **HARD MODE:** Wipe; rebuild ownership matrix.

use crate::lab_00_01_family_classify::Family;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    SizeCap,
    DotStuffing,
    TopicRoute,
    TagDictionary,
    DeviceEndpoint,
    RoomOrInbox,
}

pub fn owns(family: Family, concern: Concern) -> bool {
    match (family, concern) {
        (Family::Email, Concern::SizeCap | Concern::DotStuffing) => true,
        (Family::Broker, Concern::SizeCap | Concern::TopicRoute) => true,
        (Family::Social, Concern::RoomOrInbox | Concern::SizeCap) => true,
        (Family::Push, Concern::DeviceEndpoint | Concern::SizeCap) => true,
        (Family::Financial, Concern::TagDictionary | Concern::SizeCap) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_owns_dot_stuffing() {
        assert!(owns(Family::Email, Concern::DotStuffing));
        assert!(!owns(Family::Broker, Concern::DotStuffing));
    }

    #[test]
    fn fix_owns_tag_dictionary() {
        assert!(owns(Family::Financial, Concern::TagDictionary));
        assert!(!owns(Family::Push, Concern::TagDictionary));
    }

    #[test]
    fn all_families_care_about_size_caps() {
        for f in [
            Family::Email,
            Family::Broker,
            Family::Social,
            Family::Push,
            Family::Financial,
        ] {
            assert!(owns(f, Concern::SizeCap));
        }
    }
}
