//! Lab 09-01 — Pod selector allow
//!
//! **WHY:** NetPol applies only to pods matching podSelector.
//! **WORKED EXAMPLE:** Does this policy cover the destination pod?
//! **HARD MODE:** Wipe; rebuild applies_to.

use std::collections::BTreeMap;

pub type Labels = BTreeMap<String, String>;

pub fn labels_match(selector: &Labels, labels: &Labels) -> bool {
    if selector.is_empty() {
        return true; // empty podSelector ⇒ all pods in namespace (sketch)
    }
    selector
        .iter()
        .all(|(k, v)| labels.get(k).map(|pv| pv == v).unwrap_or(false))
}

pub fn applies_to(pod_selector: &Labels, pod_labels: &Labels) -> bool {
    labels_match(pod_selector, pod_labels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(pairs: &[(&str, &str)]) -> Labels {
        pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn empty_selector_applies_to_all() {
        assert!(applies_to(&Labels::new(), &labels(&[("app", "db")])));
    }

    #[test]
    fn equality_selector() {
        let sel = labels(&[("app", "db")]);
        assert!(applies_to(&sel, &labels(&[("app", "db"), ("tier", "data")])));
        assert!(!applies_to(&sel, &labels(&[("app", "web")])));
    }
}
