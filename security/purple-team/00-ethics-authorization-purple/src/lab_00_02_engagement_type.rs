//! Lab 00-02 — Engagement type: red / blue / purple
//!
//! **WHY:** Purple team coordinates red emulation with blue detection — taxonomy, not attack recipes.
//! **WORKED EXAMPLE:** Classify engagement and required collaboration flags.
//! **HARD MODE:** Wipe; rebuild `EngagementKind` + `collaboration_required`.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngagementKind {
    /// Authorized adversary emulation (find gaps) — still no exploit code in this track.
    Red,
    /// Detection / response / monitoring focus.
    Blue,
    /// Combined: red injects synthetic fixtures; blue detects and responds.
    Purple,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngagementProfile {
    pub kind: EngagementKind,
    pub shared_telemetry: bool,
    pub joint_debrief: bool,
}

/// Purple requires shared telemetry AND joint debrief; red/blue may opt in.
pub fn collaboration_required(kind: EngagementKind) -> (bool, bool) {
    match kind {
        EngagementKind::Purple => (true, true),
        EngagementKind::Red => (false, true),
        EngagementKind::Blue => (true, false),
    }
}

pub fn profile_valid(p: &EngagementProfile) -> bool {
    let (need_tel, need_debrief) = collaboration_required(p.kind);
    (!need_tel || p.shared_telemetry) && (!need_debrief || p.joint_debrief)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purple_requires_both() {
        assert_eq!(collaboration_required(EngagementKind::Purple), (true, true));
        let bad = EngagementProfile {
            kind: EngagementKind::Purple,
            shared_telemetry: true,
            joint_debrief: false,
        };
        assert!(!profile_valid(&bad));
        let good = EngagementProfile {
            kind: EngagementKind::Purple,
            shared_telemetry: true,
            joint_debrief: true,
        };
        assert!(profile_valid(&good));
    }

    #[test]
    fn red_and_blue_defaults() {
        assert_eq!(collaboration_required(EngagementKind::Red), (false, true));
        assert_eq!(collaboration_required(EngagementKind::Blue), (true, false));
    }
}
