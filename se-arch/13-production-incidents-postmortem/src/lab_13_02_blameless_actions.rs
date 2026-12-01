//! Lab 13-02 — Blameless action items
//!
//! **WHY:** Blame freezes learning. Actions are systemic, owned, and due-dated.
//! **WORKED EXAMPLE:** reject "be more careful"; accept "add gate X owned by Y".
//! **HARD MODE:** blank and rebuild.

#[derive(Debug, Clone)]
pub struct ActionItem {
    pub description: String,
    pub owner: String,
    pub due: String,
}

fn is_blamey(desc: &str) -> bool {
    let lower = desc.to_ascii_lowercase();
    ["careful", "mistake", "human error", "someone forgot"]
        .iter()
        .any(|p| lower.contains(p))
}

impl ActionItem {
    pub fn is_blameless(&self) -> bool {
        !is_blamey(&self.description) && !self.owner.is_empty() && !self.due.is_empty()
    }
}

pub fn filter_blameless(items: &[ActionItem]) -> Vec<ActionItem> {
    items.iter().filter(|i| i.is_blameless()).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter() {
        let items = vec![
            ActionItem {
                description: "be more careful next time".into(),
                owner: "team".into(),
                due: "2024-02-01".into(),
            },
            ActionItem {
                description: "add deploy freeze gate on error budget".into(),
                owner: "sre".into(),
                due: "2024-02-01".into(),
            },
            ActionItem {
                description: "add alert on queue depth".into(),
                owner: "".into(),
                due: "2024-02-01".into(),
            },
        ];
        let ok = filter_blameless(&items);
        assert_eq!(ok.len(), 1);
        assert!(ok[0].description.contains("error budget"));
    }
}
