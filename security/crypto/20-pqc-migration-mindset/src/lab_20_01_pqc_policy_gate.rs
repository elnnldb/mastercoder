//! Lab 20-01 — PQC / hybrid suite policy gate
//!
//! **WHY:** Migration fails open if unknown suites are accepted.
//! **WORKED EXAMPLE:** hybrid mode needs classical+pqc flags both true.
//! **HARD MODE:** Wipe; add per-endpoint overrides.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    ClassicalOnly,
    Hybrid,
    PqcPreferred,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Suite {
    pub id: &'static str,
    pub classical: bool,
    pub pqc: bool,
}

pub fn accept(mode: Mode, suite: Suite, allow: &[&str]) -> bool {
    if !allow.contains(&suite.id) {
        return false;
    }
    match mode {
        Mode::ClassicalOnly => suite.classical && !suite.pqc,
        Mode::Hybrid => suite.classical && suite.pqc,
        Mode::PqcPreferred => suite.pqc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALLOW: &[&str] = &["TLS_AES_128_GCM_SHA256", "X25519_MLKEM768", "MLKEM768"];

    #[test]
    fn classical_ok() {
        let s = Suite { id: "TLS_AES_128_GCM_SHA256", classical: true, pqc: false };
        assert!(accept(Mode::ClassicalOnly, s, ALLOW));
    }

    #[test]
    fn hybrid_requires_both() {
        let s = Suite { id: "X25519_MLKEM768", classical: true, pqc: true };
        assert!(accept(Mode::Hybrid, s, ALLOW));
        let classical_only = Suite { id: "TLS_AES_128_GCM_SHA256", classical: true, pqc: false };
        assert!(!accept(Mode::Hybrid, classical_only, ALLOW));
    }

    #[test]
    fn unknown_denied() {
        let s = Suite { id: "DIY_LATTICE", classical: false, pqc: true };
        assert!(!accept(Mode::PqcPreferred, s, ALLOW));
    }
}
