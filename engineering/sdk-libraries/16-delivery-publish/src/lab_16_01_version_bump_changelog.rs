//! Lab 16-01 — Version bump + changelog
//!
//! **WHY:** Delivery pairs SemVer bumps with Keep a Changelog sections.
//! **WORKED EXAMPLE:** bump version from Compat + append changelog entry.
//! **HARD MODE:** rebuild; keep Unreleased section discipline.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compat {
    Major,
    Minor,
    Patch,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    pub fn parse(s: &str) -> Self {
        let mut parts = s.split('.');
        let major = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let minor = parts.next().unwrap_or("0").parse().unwrap_or(0);
        let patch = parts.next().unwrap_or("0").parse().unwrap_or(0);
        Self {
            major,
            minor,
            patch,
        }
    }

    pub fn bump(self, c: Compat) -> Self {
        match c {
            Compat::Major => Self {
                major: self.major + 1,
                minor: 0,
                patch: 0,
            },
            Compat::Minor => Self {
                major: self.major,
                minor: self.minor + 1,
                patch: 0,
            },
            Compat::Patch => Self {
                major: self.major,
                minor: self.minor,
                patch: self.patch + 1,
            },
        }
    }

    pub fn to_string_version(&self) -> String {
        format!("{}.{}.{}", self.major, self.minor, self.patch)
    }
}

pub fn changelog_entry(version: &str, section: &str, bullets: &[&str]) -> String {
    let mut out = format!("## [{version}]\n\n### {section}\n");
    for b in bullets {
        out.push_str(&format!("- {b}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bump_and_notes() {
        let v = Version::parse("1.4.2").bump(Compat::Minor);
        assert_eq!(v.to_string_version(), "1.5.0");
        let notes = changelog_entry("1.5.0", "Added", &["Client::with_timeout"]);
        assert!(notes.contains("## [1.5.0]"));
        assert!(notes.contains("### Added"));
        assert!(notes.contains("Client::with_timeout"));
    }
}
