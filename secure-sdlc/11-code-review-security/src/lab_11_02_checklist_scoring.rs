//! Lab 11-02 — Checklist scoring
//!
//! **WHY:** Reviews need a pass threshold — weighted yes/no answers.
//! **WORKED EXAMPLE:** Missing AUTHZ+INJECTION fails even if others pass.
//! **HARD MODE:** Rebuild score from weights + answers.
//! DEFENSIVE ONLY.

use crate::lab_11_01_review_checklist::checklist;
use std::collections::HashMap;

pub fn score(answers: &HashMap<&str, bool>) -> (u32, u32) {
    let mut earned = 0u32;
    let mut total = 0u32;
    for item in checklist() {
        total += item.weight;
        if *answers.get(item.id).unwrap_or(&false) {
            earned += item.weight;
        }
    }
    (earned, total)
}

pub fn pass(answers: &HashMap<&str, bool>, threshold_pct: u32) -> bool {
    let (e, t) = score(answers);
    if t == 0 {
        return false;
    }
    e * 100 / t >= threshold_pct
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect() {
        let mut a = HashMap::new();
        for id in ["AUTHZ", "INJECTION", "SECRETS", "CRYPTO", "ERRORS"] {
            a.insert(id, true);
        }
        let (e, t) = score(&a);
        assert_eq!(e, t);
        assert!(pass(&a, 100));
    }

    #[test]
    fn fails_threshold() {
        let mut a = HashMap::new();
        a.insert("ERRORS", true);
        a.insert("CRYPTO", true);
        assert!(!pass(&a, 80));
    }
}
