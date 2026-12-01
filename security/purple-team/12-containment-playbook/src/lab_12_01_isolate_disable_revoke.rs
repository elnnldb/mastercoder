//! Lab 12-01 — Isolate / disable / revoke steps as data
//!
//! **WHY:** Containment is a data-driven playbook, not ad-hoc chaos.
//! **WORKED EXAMPLE:** Step kinds with target asset fields.
//! **HARD MODE:** Wipe; rebuild ContainmentStep catalog.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    IsolateHost,
    DisableAccount,
    RevokeSession,
    BlockIndicator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContainmentStep {
    pub kind: StepKind,
    pub target: String,
    pub owner: String,
}

pub fn step_label(k: StepKind) -> &'static str {
    match k {
        StepKind::IsolateHost => "isolate_host",
        StepKind::DisableAccount => "disable_account",
        StepKind::RevokeSession => "revoke_session",
        StepKind::BlockIndicator => "block_indicator",
    }
}

pub fn valid_step(s: &ContainmentStep) -> bool {
    !s.target.is_empty() && !s.owner.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps() {
        let s = ContainmentStep {
            kind: StepKind::RevokeSession,
            target: "alice@corp".into(),
            owner: "soc".into(),
        };
        assert!(valid_step(&s));
        assert_eq!(step_label(s.kind), "revoke_session");
        assert_eq!(step_label(StepKind::IsolateHost), "isolate_host");
    }
}
