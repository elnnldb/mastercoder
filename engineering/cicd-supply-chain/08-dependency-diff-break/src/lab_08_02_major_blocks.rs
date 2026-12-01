//! Lab 08-02 — major blocks
//!
//! **WHY:** Major bumps are breaking — block until explicit allow.
//! **WORKED EXAMPLE:** Diff old→new; major increase → Break.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


use crate::lab_08_01_semver_major::parse_semver;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffVerdict {
    Ok,
    Break,
    Invalid,
}

pub fn dependency_diff(old: &str, new: &str) -> DiffVerdict {
    let (Some(o), Some(n)) = (parse_semver(old), parse_semver(new)) else {
        return DiffVerdict::Invalid;
    };
    if n.major > o.major {
        DiffVerdict::Break
    } else {
        DiffVerdict::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_blocks() {
        assert_eq!(dependency_diff("1.9.0", "2.0.0"), DiffVerdict::Break);
    }

    #[test]
    fn minor_ok() {
        assert_eq!(dependency_diff("1.1.0", "1.2.0"), DiffVerdict::Ok);
        assert_eq!(dependency_diff("1.0.0", "1.0.1"), DiffVerdict::Ok);
    }
}

