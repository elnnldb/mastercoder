//! Lab 18-01 — Semver for Rust APIs
//!
//! # Learn the hard way
//!
//! Removing `pub` items or changing types is major. Adding compatible API
//! is minor. Docs/fixes are patch. Types are part of the contract.

#[derive(Debug, PartialEq)]
pub enum Bump {
    Major,
    Minor,
    Patch,
}

pub fn classify(change: &str) -> Bump {
    let c = change.to_lowercase();
    if c.contains("break") {
        Bump::Major
    } else if c.contains("feat") {
        Bump::Minor
    } else {
        Bump::Patch
    }
}

pub fn bump(ver: (u32, u32, u32), b: Bump) -> (u32, u32, u32) {
    match b {
        Bump::Major => (ver.0 + 1, 0, 0),
        Bump::Minor => (ver.0, ver.1 + 1, 0),
        Bump::Patch => (ver.0, ver.1, ver.2 + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver() {
        assert_eq!(classify("break: remove foo"), Bump::Major);
        assert_eq!(classify("feat: add bar"), Bump::Minor);
        assert_eq!(classify("fix: typo"), Bump::Patch);
        assert_eq!(bump((1, 2, 3), Bump::Major), (2, 0, 0));
        assert_eq!(bump((1, 2, 3), Bump::Minor), (1, 3, 0));
        assert_eq!(bump((1, 2, 3), Bump::Patch), (1, 2, 4));
    }
}
