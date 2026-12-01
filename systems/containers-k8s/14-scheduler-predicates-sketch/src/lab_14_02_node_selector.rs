//! Lab 14-02 — Node selector
//!
//! **WHY:** Pod nodeSelector requires matching node labels.
//! **WORKED EXAMPLE:** All selector pairs must exist on the node.
//! **HARD MODE:** Wipe; rebuild node_selector_matches.

use std::collections::BTreeMap;

pub type Labels = BTreeMap<String, String>;

pub fn node_selector_matches(selector: &Labels, node_labels: &Labels) -> bool {
    selector
        .iter()
        .all(|(k, v)| node_labels.get(k).map(|nv| nv == v).unwrap_or(false))
}

pub fn filter_nodes<'a>(
    selector: &Labels,
    nodes: &'a [(String, Labels)],
) -> Vec<&'a str> {
    nodes
        .iter()
        .filter(|(_, labels)| node_selector_matches(selector, labels))
        .map(|(name, _)| name.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(pairs: &[(&str, &str)]) -> Labels {
        pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn empty_selector_matches_all() {
        assert!(node_selector_matches(&Labels::new(), &labels(&[("zone", "a")])));
    }

    #[test]
    fn filters_nodes() {
        let sel = labels(&[("disk", "ssd")]);
        let nodes = vec![
            ("n1".into(), labels(&[("disk", "ssd"), ("zone", "a")])),
            ("n2".into(), labels(&[("disk", "hdd")])),
        ];
        assert_eq!(filter_nodes(&sel, &nodes), vec!["n1"]);
    }
}
