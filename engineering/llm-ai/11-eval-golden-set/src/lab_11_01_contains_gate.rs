//! Lab 11-01 — Golden expected-contains gate
//!
//! **WHY:** Eval harnesses assert model output contains required substrings.
//! **WORKED EXAMPLE:** Case → expected contains → Pass/Fail.
//! **HARD MODE:** Wipe; rebuild run_case.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenCase {
    pub id: String,
    pub expected_contains: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
}

pub fn run_case(case: &GoldenCase, output: &str) -> Verdict {
    if case
        .expected_contains
        .iter()
        .all(|s| output.contains(s.as_str()))
    {
        Verdict::Pass
    } else {
        Verdict::Fail
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_substrings() {
        let c = GoldenCase {
            id: "capitals".into(),
            expected_contains: vec!["Paris".into(), "France".into()],
        };
        assert_eq!(
            run_case(&c, "Paris is the capital of France."),
            Verdict::Pass
        );
        assert_eq!(run_case(&c, "Paris only"), Verdict::Fail);
    }

    #[test]
    fn empty_expected_passes() {
        let c = GoldenCase {
            id: "any".into(),
            expected_contains: vec![],
        };
        assert_eq!(run_case(&c, "whatever"), Verdict::Pass);
    }
}
