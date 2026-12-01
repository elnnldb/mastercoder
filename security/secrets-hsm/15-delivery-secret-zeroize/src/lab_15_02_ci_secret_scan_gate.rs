//! Lab 15-02 — CI secret-scan gate sketch
//!
//! **WHY:** CI should fail closed when high-entropy secret-like tokens appear in source.
//! **WORKED EXAMPLE:** detect `sk_live_` / `AKIA` style prefixes and long hex blobs.
//! **HARD MODE:** Wipe; rebuild scanner from pattern list alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub reason: String,
}

const PREFIXES: &[&str] = &["sk_live_", "sk_test_", "AKIA", "ghp_", "xoxb-"];

pub fn scan_source(text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line_no = i + 1;
        for p in PREFIXES {
            if line.contains(p) {
                out.push(Finding {
                    line: line_no,
                    reason: format!("prefix:{p}"),
                });
            }
        }
        // long hex-ish token (≥32 hex chars contiguous)
        if contains_long_hex(line, 32) {
            out.push(Finding {
                line: line_no,
                reason: "long_hex".into(),
            });
        }
    }
    out
}

fn contains_long_hex(s: &str, min: usize) -> bool {
    let mut run = 0usize;
    for c in s.chars() {
        if c.is_ascii_hexdigit() {
            run += 1;
            if run >= min {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

pub fn ci_gate(text: &str) -> Result<(), Vec<Finding>> {
    let findings = scan_source(text);
    if findings.is_empty() {
        Ok(())
    } else {
        Err(findings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_passes() {
        assert!(ci_gate("fn main() { println!(\"ok\"); }\n").is_ok());
    }

    #[test]
    fn detects_prefix() {
        let r = ci_gate("let k = \"sk_live_example\";\n");
        assert!(r.is_err());
    }

    #[test]
    fn detects_long_hex() {
        let hex = "a".repeat(32);
        let src = format!("const X: &str = \"{hex}\";\n");
        assert!(ci_gate(&src).is_err());
    }
}
