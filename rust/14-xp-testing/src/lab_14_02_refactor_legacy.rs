//! Lab 14-02 — Refactor legacy
//!
//! # Learn the hard way
//!
//! Behavior is locked by tests. Clean the mess; do not change outputs.
//! If a refactor needs a test change, you changed behavior — stop.

/// Clean formatter (was a nested-if string-concat mess).
pub fn format_report(name: &str, score: i32, passed: bool) -> String {
    let tag = if passed { "PASS" } else { "FAIL" };
    format!("{name}: {score} [{tag}]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format() {
        assert_eq!(format_report("scan", 10, true), "scan: 10 [PASS]");
        assert_eq!(format_report("scan", 0, false), "scan: 0 [FAIL]");
    }
}
