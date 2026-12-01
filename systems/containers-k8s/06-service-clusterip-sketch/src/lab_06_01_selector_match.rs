//! Lab 06-01 — Selector match
//!
//! **WHY:** Services select pods via equality label selectors.
//! **WORKED EXAMPLE:** All selector key/value pairs must be present on the pod.
//! **HARD MODE:** Wipe; rebuild selector_matches.

use std::collections::BTreeMap;

pub type Labels = BTreeMap<String, String>;

pub fn selector_matches(selector: &Labels, pod_labels: &Labels) -> bool {
    if selector.is_empty() {
        return false; // empty selector matches nothing in this sketch (explicit)
    }
    selector.iter().all(|(k, v)| pod_labels.get(k) == Some(v))
}

pub fn parse_selector(pairs: &[(&str, &str)]) -> Labels {
    pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_when_all_keys_present() {
        let sel = parse_selector(&[("app", "web"), ("tier", "front")]);
        let pod = parse_selector(&[("app", "web"), ("tier", "front"), ("ver", "1")]);
        assert!(selector_matches(&sel, &pod));
    }

    #[test]
    fn fails_on_missing_or_mismatch() {
        let sel = parse_selector(&[("app", "web")]);
        let pod = parse_selector(&[("app", "api")]);
        assert!(!selector_matches(&sel, &pod));
        assert!(!selector_matches(&sel, &Labels::new()));
    }

    #[test]
    fn empty_selector_matches_nothing() {
        assert!(!selector_matches(&Labels::new(), &parse_selector(&[("a", "b")])));
    }
}
