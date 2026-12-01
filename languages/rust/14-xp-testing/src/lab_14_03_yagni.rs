//! Lab 14-03 — YAGNI written answers
//!
//! # Learn the hard way
//!
//! Abstraction before the second real use is usually ego, not engineering.
//! Read `labs/14-03-yagni-katas.md`.

use std::collections::HashMap;

pub fn answers() -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert(
        "over_abstract",
        "Wait for a second concrete store before a generic Repository; YAGNI beats premature frameworks.".into(),
    );
    m.insert(
        "second_use",
        "Extract on the third copy of the retry helper — duplication then signals a real shared need.".into(),
    );
    m.insert(
        "extract_trait",
        "God trait smell — split with ISP into narrow traits callers actually need.".into(),
    );
    m.insert(
        "async_runtime",
        "Use tokio until constraints force a mini-runtime; custom executors are rarely needed.".into(),
    );
    m.insert(
        "unsafe_for_speed",
        "Reject unsafe without a benchmark proving the hot path; measure first, safe code second.".into(),
    );
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_cue(s: &str, cues: &[&str]) -> bool {
        let lower = s.to_lowercase();
        cues.iter().any(|c| lower.contains(c))
    }

    #[test]
    fn has_keyed_answers() {
        let a = answers();
        let cases: &[(&str, &[&str])] = &[
            ("over_abstract", &["second", "yagni", "premature", "wait", "concrete"]),
            ("second_use", &["third", "duplicat", "extract", "repeat", "copy"]),
            ("extract_trait", &["isp", "narrow", "segregat", "god", "split", "interface"]),
            ("async_runtime", &["tokio", "yagni", "need", "mini-runtime", "executor"]),
            ("unsafe_for_speed", &["benchmark", "measure", "profil", "safe", "proof"]),
        ];
        for (k, cues) in cases {
            let s = a.get(k).unwrap_or_else(|| panic!("missing key {k}"));
            assert!(s.len() >= 20, "{k}: answer too short");
            assert!(has_cue(s, cues), "{k}: expected one of {cues:?} in {s:?}");
        }
    }
}
