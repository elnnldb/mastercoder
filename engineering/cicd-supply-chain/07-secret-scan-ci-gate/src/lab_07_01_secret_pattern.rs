//! Lab 07-01 — secret pattern
//!
//! **WHY:** CI secret scan matches high-signal patterns.
//! **WORKED EXAMPLE:** Detect AWS-like and private-key markers in text.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.

pub fn looks_like_secret(line: &str) -> bool {
    let l = line.to_ascii_lowercase();
    l.contains("akia") // AWS access key id prefix sketch
        || l.contains("begin private key")
        || l.contains("xoxb-") // slack bot token sketch
        || l.contains("ghp_")
}

pub fn find_secret_lines(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| looks_like_secret(line).then_some(i + 1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_markers() {
        assert!(looks_like_secret("AKIAIOSFODNN7EXAMPLE"));
        assert!(looks_like_secret("-----BEGIN PRIVATE KEY-----"));
        assert!(!looks_like_secret("hello world"));
    }

    #[test]
    fn line_numbers() {
        let t = "ok\nghp_xxx\nok";
        assert_eq!(find_secret_lines(t), vec![2]);
    }
}
