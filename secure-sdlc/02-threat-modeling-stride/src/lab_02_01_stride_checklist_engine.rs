//! Lab 02-01 — STRIDE checklist engine
//!
//! **WHY:** STRIDE is a checklist engine over DFD elements — not a slide deck.
//! **WORKED EXAMPLE:** Process elements get all six; data store skips Spoofing of identity.
//! **HARD MODE:** Rebuild evaluate() from category rules only.
//! DEFENSIVE ONLY — threat modeling phase.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stride {
    Spoofing,
    Tampering,
    Repudiation,
    InformationDisclosure,
    DenialOfService,
    ElevationOfPrivilege,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementKind {
    ExternalEntity,
    Process,
    DataStore,
    DataFlow,
}

pub fn checklist_for(kind: ElementKind) -> Vec<Stride> {
    use Stride::*;
    match kind {
        ElementKind::ExternalEntity => vec![Spoofing, Repudiation],
        ElementKind::Process => vec![
            Spoofing,
            Tampering,
            Repudiation,
            InformationDisclosure,
            DenialOfService,
            ElevationOfPrivilege,
        ],
        ElementKind::DataStore => {
            vec![Tampering, Repudiation, InformationDisclosure, DenialOfService]
        }
        ElementKind::DataFlow => {
            vec![Tampering, InformationDisclosure, DenialOfService]
        }
    }
}

pub fn unanswered(kind: ElementKind, answered: &[Stride]) -> Vec<Stride> {
    checklist_for(kind)
        .into_iter()
        .filter(|c| !answered.contains(c))
        .collect()
}

pub fn complete(kind: ElementKind, answered: &[Stride]) -> bool {
    unanswered(kind, answered).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_has_six() {
        assert_eq!(checklist_for(ElementKind::Process).len(), 6);
    }

    #[test]
    fn data_flow_incomplete_without_dos() {
        use Stride::*;
        let answered = [Tampering, InformationDisclosure];
        let missing = unanswered(ElementKind::DataFlow, &answered);
        assert_eq!(missing, vec![DenialOfService]);
        assert!(!complete(ElementKind::DataFlow, &answered));
    }

    #[test]
    fn store_complete() {
        use Stride::*;
        let answered = [Tampering, Repudiation, InformationDisclosure, DenialOfService];
        assert!(complete(ElementKind::DataStore, &answered));
    }
}
