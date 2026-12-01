//! Lab 07-02 — secret deny gate
//!
//! **WHY:** Any secret hit fails the CI gate.
//! **WORKED EXAMPLE:** Fail closed on pattern match.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_07_01_secret_pattern::find_secret_lines;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanVerdict {
    Pass,
    Deny,
}

pub fn secret_scan_gate(text: &str) -> ScanVerdict {
    if find_secret_lines(text).is_empty() {
        ScanVerdict::Pass
    } else {
        ScanVerdict::Deny
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_passes() {
        assert_eq!(secret_scan_gate("fn main() {}"), ScanVerdict::Pass);
    }

    #[test]
    fn secret_denies() {
        assert_eq!(secret_scan_gate("token=xoxb-123"), ScanVerdict::Deny);
    }
}

