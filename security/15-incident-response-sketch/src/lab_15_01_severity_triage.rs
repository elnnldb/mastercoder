//! Lab 15-01 — Incident severity triage
//!
//! **WHY:** IR starts with consistent severity from scope + data class.
//! **WORKED EXAMPLE:** restricted + external = Sev1.
//! **HARD MODE:** Rebuild triage matrix.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Classification {
    Public,
    Internal,
    Confidential,
    Restricted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Sev {
    Sev1 = 1,
    Sev2 = 2,
    Sev3 = 3,
    Sev4 = 4,
}

pub fn triage(classification: Classification, external: bool, confirmed: bool) -> Sev {
    if !confirmed {
        return if matches!(
            classification,
            Classification::Confidential | Classification::Restricted
        ) {
            Sev::Sev3
        } else {
            Sev::Sev4
        };
    }
    if classification == Classification::Restricted && external {
        return Sev::Sev1;
    }
    if matches!(
        classification,
        Classification::Confidential | Classification::Restricted
    ) {
        return Sev::Sev2;
    }
    Sev::Sev3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sev1() {
        assert_eq!(
            triage(Classification::Restricted, true, true),
            Sev::Sev1
        );
    }

    #[test]
    fn unconfirmed() {
        assert_eq!(
            triage(Classification::Public, false, false),
            Sev::Sev4
        );
    }
}
