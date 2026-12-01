//! Lab 13-02 — Tabletop inject timeline
//!
//! **WHY:** Injects are timed narrative prompts — synthetic, authorized, labeled.
//! **WORKED EXAMPLE:** Sort injects by minute; reject unlabeled.
//! **HARD MODE:** Wipe; rebuild timeline sort + validation.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabletopInject {
    pub minute: u32,
    pub title: String,
    pub synthetic: bool,
}

pub fn valid_inject(i: &TabletopInject) -> bool {
    i.synthetic && !i.title.is_empty()
}

pub fn sort_timeline(mut injects: Vec<TabletopInject>) -> Vec<TabletopInject> {
    injects.sort_by_key(|i| i.minute);
    injects
}

pub fn timeline_ready(injects: &[TabletopInject]) -> bool {
    !injects.is_empty() && injects.iter().all(valid_inject)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_and_validates() {
        let raw = vec![
            TabletopInject { minute: 30, title: "alert fires".into(), synthetic: true },
            TabletopInject { minute: 5, title: "user reports".into(), synthetic: true },
        ];
        let sorted = sort_timeline(raw);
        assert_eq!(sorted[0].minute, 5);
        assert!(timeline_ready(&sorted));
    }

    #[test]
    fn rejects_non_synthetic() {
        assert!(!valid_inject(&TabletopInject {
            minute: 1,
            title: "x".into(),
            synthetic: false,
        }));
    }
}
