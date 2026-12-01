//! Lab 16-03 — Profile decisions
//!
//! # Learn the hard way
//!
//! LTO and strip are release knobs with real link-time / debug costs.
//! Know when you pay them.

use std::collections::HashMap;

pub fn profile_answers() -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert(
        "when_lto",
        "Enable thin LTO on release builds when binary size or runtime perf matters enough to pay link time.".into(),
    );
    m.insert(
        "when_strip",
        "Strip symbols on shipped release binaries to cut size; keep an unstripped build for crash debug.".into(),
    );
    m.insert(
        "debug_in_prod",
        "Keep line tables / debug info when you must symbolicate production crashes; otherwise strip.".into(),
    );
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        let a = profile_answers();
        let cases: &[(&str, &[&str])] = &[
            ("when_lto", &["release", "size", "perf", "link", "thin", "fat"]),
            ("when_strip", &["symbol", "size", "binary", "debug", "strip"]),
            ("debug_in_prod", &["debug", "info", "line", "symbol", "crash", "profiler"]),
        ];
        for (k, cues) in cases {
            let s = a.get(k).unwrap_or_else(|| panic!("missing {k}"));
            assert!(s.len() >= 20, "{k} too short");
            let lower = s.to_lowercase();
            assert!(cues.iter().any(|c| lower.contains(c)), "{k}: {s:?}");
        }
    }
}
