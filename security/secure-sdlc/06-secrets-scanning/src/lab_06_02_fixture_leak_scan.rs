//! Lab 06-02 — Scan fixtures YOU create
//!
//! **WHY:** CI secrets gate runs detectors over a fixture corpus you own.
//! **WORKED EXAMPLE:** clean.conf passes; leak.conf fails gate.
//! **HARD MODE:** Rebuild gate from Hit list + fail-closed policy.
//! DEFENSIVE ONLY — all secrets below are fake teaching fixtures.

use crate::lab_06_01_api_key_regex::{scan_text, Hit};

pub struct Fixture {
    pub name: &'static str,
    pub body: &'static str,
}

pub fn teaching_fixtures() -> Vec<Fixture> {
    vec![
        Fixture {
            name: "clean.conf",
            body: "endpoint=https://api.example.com\ntimeout=30\n",
        },
        Fixture {
            name: "leak.conf",
            body: "# FAKE teaching secret — do not use\napi_key=ffffffffffffffffffffffffffffffff\n",
        },
        Fixture {
            name: "aws.env",
            body: "# FAKE\nAWS_ACCESS_KEY_ID=AKIAXXXXXXXXXXXXXXXX\n",
        },
    ]
}

pub fn scan_fixtures(fixtures: &[Fixture]) -> Vec<(String, Vec<Hit>)> {
    fixtures
        .iter()
        .map(|f| (f.name.to_string(), scan_text(f.body)))
        .filter(|(_, hits)| !hits.is_empty())
        .collect()
}

pub fn gate_pass(fixtures: &[Fixture]) -> bool {
    scan_fixtures(fixtures).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_alone_passes() {
        let clean = [Fixture {
            name: "clean.conf",
            body: "endpoint=https://api.example.com\n",
        }];
        assert!(gate_pass(&clean));
    }

    #[test]
    fn corpus_fails_on_leaks() {
        let all = teaching_fixtures();
        assert!(!gate_pass(&all));
        let leaked = scan_fixtures(&all);
        assert!(leaked.iter().any(|(n, _)| n == "leak.conf"));
        assert!(leaked.iter().any(|(n, _)| n == "aws.env"));
    }
}
