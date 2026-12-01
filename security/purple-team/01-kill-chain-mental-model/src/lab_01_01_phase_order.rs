//! Lab 01-01 — Kill-chain phase order
//!
//! **WHY:** Defenders use kill-chain phases as a shared vocabulary — not as an attack recipe.
//! **WORKED EXAMPLE:** Canonical order + next-phase lookup.
//! **HARD MODE:** Wipe; rebuild phase enum + ordering.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum KillChainPhase {
    Reconnaissance = 0,
    Weaponization = 1,
    Delivery = 2,
    Exploitation = 3,
    Installation = 4,
    CommandAndControl = 5,
    ActionsOnObjectives = 6,
}

pub fn phase_name(p: KillChainPhase) -> &'static str {
    match p {
        KillChainPhase::Reconnaissance => "reconnaissance",
        KillChainPhase::Weaponization => "weaponization",
        KillChainPhase::Delivery => "delivery",
        KillChainPhase::Exploitation => "exploitation",
        KillChainPhase::Installation => "installation",
        KillChainPhase::CommandAndControl => "command-and-control",
        KillChainPhase::ActionsOnObjectives => "actions-on-objectives",
    }
}

pub fn next_phase(p: KillChainPhase) -> Option<KillChainPhase> {
    match p {
        KillChainPhase::Reconnaissance => Some(KillChainPhase::Weaponization),
        KillChainPhase::Weaponization => Some(KillChainPhase::Delivery),
        KillChainPhase::Delivery => Some(KillChainPhase::Exploitation),
        KillChainPhase::Exploitation => Some(KillChainPhase::Installation),
        KillChainPhase::Installation => Some(KillChainPhase::CommandAndControl),
        KillChainPhase::CommandAndControl => Some(KillChainPhase::ActionsOnObjectives),
        KillChainPhase::ActionsOnObjectives => None,
    }
}

pub fn canonical_order() -> [KillChainPhase; 7] {
    [
        KillChainPhase::Reconnaissance,
        KillChainPhase::Weaponization,
        KillChainPhase::Delivery,
        KillChainPhase::Exploitation,
        KillChainPhase::Installation,
        KillChainPhase::CommandAndControl,
        KillChainPhase::ActionsOnObjectives,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_is_canonical() {
        let o = canonical_order();
        for w in o.windows(2) {
            assert!(w[0] < w[1]);
        }
        assert_eq!(phase_name(KillChainPhase::Delivery), "delivery");
    }

    #[test]
    fn next_advances_until_end() {
        assert_eq!(next_phase(KillChainPhase::Delivery), Some(KillChainPhase::Exploitation));
        assert_eq!(next_phase(KillChainPhase::ActionsOnObjectives), None);
    }
}
