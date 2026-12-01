//! Lab 04-02 — dtls srtp policy
//!
//! **WHY:** Policy requires fingerprint present before SRTP setup (structure).
//! **WORKED EXAMPLE:** Fail closed without fingerprint.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_04_01_fingerprint_fields::Fingerprint;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyVerdict {
    AllowSetup,
    Block,
}

pub fn dtls_srtp_policy(fp: Option<&Fingerprint>) -> PolicyVerdict {
    match fp {
        Some(f) if !f.value.is_empty() => PolicyVerdict::AllowSetup,
        _ => PolicyVerdict::Block,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_fp() {
        assert_eq!(dtls_srtp_policy(None), PolicyVerdict::Block);
        let f = Fingerprint {
            algorithm: "sha-256".into(),
            value: "AA".into(),
        };
        assert_eq!(dtls_srtp_policy(Some(&f)), PolicyVerdict::AllowSetup);
    }
}

