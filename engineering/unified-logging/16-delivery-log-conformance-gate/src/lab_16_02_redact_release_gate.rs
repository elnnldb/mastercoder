//! Lab 16-02 — Redact release gate
//!
//! **WHY:** Secrets in fixtures must block release.
//! **WORKED EXAMPLE:** Detect api_key= / password= patterns.
//! **HARD MODE:** Wipe; rebuild redact_gate.
//! **FIDELITY:** Pattern gate sketch for CI release.
//! **SAFETY:** Defense — block shipping secret-bearing log samples.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    Allow,
    Block,
}

fn looks_secret_leak(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("password=")
        || lower.contains("api_key=")
        || lower.contains("token=")
        || lower.contains("authorization: bearer ")
}

pub fn redact_release_gate(lines: &[&str]) -> Gate {
    if lines.iter().any(|l| looks_secret_leak(l)) {
        Gate::Block
    } else {
        Gate::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_secret_patterns() {
        assert_eq!(
            redact_release_gate(&["user=ada password=s3cret"]),
            Gate::Block
        );
        assert_eq!(
            redact_release_gate(&["api_key=sk-live-123"]),
            Gate::Block
        );
    }

    #[test]
    fn allows_clean() {
        assert_eq!(
            redact_release_gate(&["service=api msg=ok level=info"]),
            Gate::Allow
        );
    }
}
