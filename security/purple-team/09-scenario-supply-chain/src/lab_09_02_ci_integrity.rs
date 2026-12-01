//! Lab 09-02 — CI integrity detection fixtures
//!
//! **WHY:** Unsigned artifacts and unexpected workflow actors are detective signals.
//! **WORKED EXAMPLE:** Flag CI build when unsigned or actor not allowlisted.
//! **HARD MODE:** Wipe; rebuild CI integrity detector.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone)]
pub struct CiArtifactEvent {
    pub workflow: String,
    pub actor: String,
    pub signed: bool,
    pub reproducible_claimed: bool,
}

pub fn ci_integrity_alert(ev: &CiArtifactEvent, allowlisted_actors: &[&str]) -> Option<&'static str> {
    if !ev.signed {
        return Some("UNSIGNED_ARTIFACT");
    }
    if !allowlisted_actors.contains(&ev.actor.as_str()) {
        return Some("UNEXPECTED_ACTOR");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsigned() {
        let ev = CiArtifactEvent {
            workflow: "release".into(),
            actor: "bot".into(),
            signed: false,
            reproducible_claimed: false,
        };
        assert_eq!(ci_integrity_alert(&ev, &["bot"]), Some("UNSIGNED_ARTIFACT"));
    }

    #[test]
    fn unexpected_actor() {
        let ev = CiArtifactEvent {
            workflow: "release".into(),
            actor: "stranger".into(),
            signed: true,
            reproducible_claimed: true,
        };
        assert_eq!(ci_integrity_alert(&ev, &["bot"]), Some("UNEXPECTED_ACTOR"));
    }

    #[test]
    fn clean() {
        let ev = CiArtifactEvent {
            workflow: "release".into(),
            actor: "bot".into(),
            signed: true,
            reproducible_claimed: true,
        };
        assert_eq!(ci_integrity_alert(&ev, &["bot"]), None);
    }
}
