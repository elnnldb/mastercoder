//! Lab 13-01 — Facilitator checklist
//!
//! **WHY:** Tabletop quality depends on prep: objectives, roles, injects, AAR slot.
//! **WORKED EXAMPLE:** Checklist must be complete before start.
//! **HARD MODE:** Wipe; rebuild facilitator gate.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct FacilitatorChecklist {
    pub objectives_defined: bool,
    pub roles_assigned: bool,
    pub injects_prepared: bool,
    pub aar_slot_scheduled: bool,
    pub roe_acknowledged: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabletopError {
    IncompleteChecklist,
}

pub fn can_start(c: &FacilitatorChecklist) -> Result<(), TabletopError> {
    if c.objectives_defined
        && c.roles_assigned
        && c.injects_prepared
        && c.aar_slot_scheduled
        && c.roe_acknowledged
    {
        Ok(())
    } else {
        Err(TabletopError::IncompleteChecklist)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_requires_all() {
        let mut c = FacilitatorChecklist {
            objectives_defined: true,
            roles_assigned: true,
            injects_prepared: true,
            aar_slot_scheduled: true,
            roe_acknowledged: true,
        };
        assert_eq!(can_start(&c), Ok(()));
        c.roe_acknowledged = false;
        assert_eq!(can_start(&c), Err(TabletopError::IncompleteChecklist));
    }
}
