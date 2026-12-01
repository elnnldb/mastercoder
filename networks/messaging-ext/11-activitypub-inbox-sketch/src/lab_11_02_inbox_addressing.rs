//! Lab 11-02 — ActivityPub inbox addressing
//!
//! **WHY:** Delivery targets come from to/cc/audience actor inbox URLs.
//! **WORKED EXAMPLE:** Collect unique inbox targets; cap fanout.
//! **HARD MODE:** Wipe; rebuild — no spam/flood recipes.

pub const MAX_TARGETS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addressing {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub audience: Vec<String>,
}

pub fn inbox_targets(a: &Addressing) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for url in a.to.iter().chain(a.cc.iter()).chain(a.audience.iter()) {
        if url.is_empty() || !url.starts_with("https://") {
            return None;
        }
        if !out.contains(url) {
            out.push(url.clone());
        }
        if out.len() > MAX_TARGETS {
            return None;
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedups_targets() {
        let a = Addressing {
            to: vec!["https://a/inbox".into()],
            cc: vec!["https://a/inbox".into(), "https://b/inbox".into()],
            audience: vec![],
        };
        let t = inbox_targets(&a).unwrap();
        assert_eq!(t, vec!["https://a/inbox", "https://b/inbox"]);
    }

    #[test]
    fn rejects_non_https_or_empty() {
        let a = Addressing {
            to: vec!["http://insecure/inbox".into()],
            cc: vec![],
            audience: vec![],
        };
        assert!(inbox_targets(&a).is_none());
    }
}
