//! Lab 09-01 — Secret-pattern detect
//!
//! **WHY:** Trade-secret markers and API-key-like patterns must not egress to AI tools.
//! **WORKED EXAMPLE:** Detect CONFIDENTIAL: / TS- prefixes and key-shaped tokens.
//! **HARD MODE:** Wipe; rebuild find_secret_patterns.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

pub fn find_secret_patterns(text: &str) -> Vec<String> {
    let mut hits = Vec::new();
    let upper = text.to_uppercase();
    if upper.contains("CONFIDENTIAL:") || upper.contains("TRADE SECRET") {
        hits.push("marker".into());
    }
    for tok in text.split_whitespace() {
        if tok.starts_with("TS-") && tok.len() >= 6 {
            hits.push(tok.to_string());
        }
        if tok.starts_with("sk_live_") {
            hits.push(tok.to_string());
        }
    }
    hits
}

pub fn has_secrets(text: &str) -> bool {
    !find_secret_patterns(text).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_markers() {
        assert!(has_secrets("CONFIDENTIAL: formula"));
        assert!(has_secrets("id TS-12345 here"));
        assert!(!has_secrets("ordinary text"));
    }
}
