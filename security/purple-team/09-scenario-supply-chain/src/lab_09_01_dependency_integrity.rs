//! Lab 09-01 — Dependency lock / hash integrity
//!
//! **WHY:** Lockfile hash mismatch is a detection opportunity for supply-chain scenarios.
//! **WORKED EXAMPLE:** Compare expected vs observed package digest.
//! **HARD MODE:** Wipe; rebuild integrity check.
//! AUTHORIZED PURPLE TEAM ONLY — authorized environments; offense = adversary emulation for defense. No exploit/PoC/payload/malware code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedDep {
    pub name: String,
    pub version: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrityFinding {
    Ok,
    HashMismatch,
    MissingLock,
}

pub fn check_dep(locked: Option<&LockedDep>, observed_sha256: &str) -> IntegrityFinding {
    match locked {
        None => IntegrityFinding::MissingLock,
        Some(l) if l.sha256 == observed_sha256 => IntegrityFinding::Ok,
        Some(_) => IntegrityFinding::HashMismatch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_and_mismatch() {
        let l = LockedDep {
            name: "serde".into(),
            version: "1.0.0".into(),
            sha256: "abc".into(),
        };
        assert_eq!(check_dep(Some(&l), "abc"), IntegrityFinding::Ok);
        assert_eq!(check_dep(Some(&l), "zzz"), IntegrityFinding::HashMismatch);
        assert_eq!(check_dep(None, "abc"), IntegrityFinding::MissingLock);
    }
}
