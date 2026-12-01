//! Lab 15-02 — Containment step order
//!
//! **WHY:** Contain before eradicate before recover — wrong order worsens blast.
//! **WORKED EXAMPLE:** isolate → revoke → preserve evidence → eradicate → recover.
//! **HARD MODE:** Rebuild ordering validator.
//! DEFENSIVE ONLY.

use std::collections::HashSet;

pub const CANONICAL: &[&str] = &[
    "isolate",
    "revoke_credentials",
    "preserve_evidence",
    "eradicate",
    "recover",
    "lessons_learned",
];

pub fn is_valid_order(steps: &[&str]) -> bool {
    let mut idxs = Vec::new();
    for s in steps {
        match CANONICAL.iter().position(|c| c == s) {
            Some(i) => idxs.push(i),
            None => return false,
        }
    }
    let mut sorted = idxs.clone();
    sorted.sort();
    idxs == sorted && idxs.len() == idxs.iter().collect::<HashSet<_>>().len()
}

pub fn next_step(done: &HashSet<&str>) -> Option<&'static str> {
    CANONICAL.iter().copied().find(|s| !done.contains(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order() {
        assert!(is_valid_order(CANONICAL));
        assert!(!is_valid_order(&["recover", "isolate"]));
        assert_eq!(next_step(&HashSet::new()), Some("isolate"));
        let all: HashSet<&str> = CANONICAL.iter().copied().collect();
        assert_eq!(next_step(&all), None);
    }
}
