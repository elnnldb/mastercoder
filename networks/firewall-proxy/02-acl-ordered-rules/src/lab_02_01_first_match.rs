//! Lab 02-01 — First-match ACL evaluation
//!
//! **WHY:** Order matters — first hit wins.
//! **WORKED EXAMPLE:** Walk ordered rules until match.
//! **HARD MODE:** Wipe; rebuild `evaluate_first_match`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Deny,
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub id: String,
    pub match_dst_port: u16,
    pub verdict: Verdict,
}

pub fn evaluate_first_match(rules: &[Rule], dst_port: u16) -> Option<&Rule> {
    rules.iter().find(|r| r.match_dst_port == dst_port)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules() -> Vec<Rule> {
        vec![
            Rule {
                id: "r1".into(),
                match_dst_port: 22,
                verdict: Verdict::Deny,
            },
            Rule {
                id: "r2".into(),
                match_dst_port: 443,
                verdict: Verdict::Allow,
            },
            Rule {
                id: "r3".into(),
                match_dst_port: 443,
                verdict: Verdict::Deny,
            },
        ]
    }

    #[test]
    fn first_match_wins() {
        let rs = rules();
        let hit = evaluate_first_match(&rs, 443).unwrap();
        assert_eq!(hit.id, "r2");
        assert_eq!(hit.verdict, Verdict::Allow);
    }

    #[test]
    fn no_match() {
        assert!(evaluate_first_match(&rules(), 8080).is_none());
    }
}
