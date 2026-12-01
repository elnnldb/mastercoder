//! Lab 06-02 — First matching rule id
//!
//! **WHY:** Alerts need stable rule identifiers.
//! **WORKED EXAMPLE:** Ordered rules; first hit wins.
//! **HARD MODE:** Wipe; rebuild `match_rules`.
//! AUTHORIZED LAB ONLY — Suricata/Snort *concepts*; not evasion.

use crate::lab_06_01_pattern_match_slice::pattern_matches;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub pattern: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub id: String,
}

pub fn match_rules(payload: &[u8], rules: &[Rule]) -> Option<Hit> {
    for r in rules {
        if pattern_matches(payload, &r.pattern) {
            return Some(Hit { id: r.id.clone() });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_id_wins() {
        let rules = vec![
            Rule {
                id: "r-sql".into(),
                pattern: b"SELECT".to_vec(),
            },
            Rule {
                id: "r-later".into(),
                pattern: b"SELECT".to_vec(),
            },
        ];
        assert_eq!(
            match_rules(b"x SELECT y", &rules),
            Some(Hit { id: "r-sql".into() })
        );
        assert!(match_rules(b"clean", &rules).is_none());
    }
}
