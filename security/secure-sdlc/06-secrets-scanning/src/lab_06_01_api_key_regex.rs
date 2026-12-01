//! Lab 06-01 — API key regex detectors
//!
//! **WHY:** Catch leaked keys in source/fixtures before they ship.
//! **WORKED EXAMPLE:** Fake AWS-like and GitHub-like patterns on teaching fixtures.
//! **HARD MODE:** Add a third detector from the pattern table alone.
//! DEFENSIVE ONLY — patterns match FIXTURES YOU CREATE, never hunt real secrets.

use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub detector: &'static str,
    pub excerpt: String,
}

fn re_aws() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"AKIA[0-9A-Z]{16}").unwrap())
}

fn re_github() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"ghp_[A-Za-z0-9]{20,}").unwrap())
}

fn re_generic_hex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?i)api[_-]?key\s*=\s*[a-f0-9]{32}").unwrap())
}

pub fn scan_text(text: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    for m in re_aws().find_iter(text) {
        hits.push(Hit {
            detector: "aws_access_key_id_fixture",
            excerpt: m.as_str().to_string(),
        });
    }
    for m in re_github().find_iter(text) {
        hits.push(Hit {
            detector: "github_pat_fixture",
            excerpt: m.as_str().to_string(),
        });
    }
    for m in re_generic_hex().find_iter(text) {
        hits.push(Hit {
            detector: "generic_api_key_fixture",
            excerpt: m.as_str().to_string(),
        });
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_fake_aws() {
        // Teaching fixture only — not a real key.
        let text = "export AWS_KEY=AKIAXXXXXXXXXXXXXXXX";
        let hits = scan_text(text);
        assert!(hits.iter().any(|h| h.detector == "aws_access_key_id_fixture"));
    }

    #[test]
    fn detects_fake_github() {
        let text = "token=ghp_abcdefghijklmnopqrstuvwxyz12";
        assert!(scan_text(text)
            .iter()
            .any(|h| h.detector == "github_pat_fixture"));
    }

    #[test]
    fn clean_text() {
        assert!(scan_text("hello world no secrets").is_empty());
    }
}
