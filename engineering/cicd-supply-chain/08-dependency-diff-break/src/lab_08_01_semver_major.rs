//! Lab 08-01 — semver major
//!
//! **WHY:** Dependency break detection starts with SemVer major.
//! **WORKED EXAMPLE:** Parse major from X.Y.Z.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

pub fn parse_semver(s: &str) -> Option<SemVer> {
    let mut parts = s.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(SemVer { major, minor, patch })
}

pub fn major_of(s: &str) -> Option<u64> {
    parse_semver(s).map(|v| v.major)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        assert_eq!(parse_semver("1.2.3"), Some(SemVer { major: 1, minor: 2, patch: 3 }));
        assert_eq!(major_of("2.0.0"), Some(2));
    }

    #[test]
    fn rejects() {
        assert!(parse_semver("1.2").is_none());
        assert!(parse_semver("a.b.c").is_none());
    }
}

