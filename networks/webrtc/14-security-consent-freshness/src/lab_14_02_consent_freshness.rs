//! Lab 14-02 — consent freshness
//!
//! **WHY:** Stale consent → connection must not send media.
//! **WORKED EXAMPLE:** Freshness gate.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_14_01_consent_timer::{consent_age_ms, ConsentState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsentVerdict {
    Fresh,
    Stale,
}

pub fn consent_freshness(c: ConsentState) -> ConsentVerdict {
    if consent_age_ms(c) > c.timeout_ms {
        ConsentVerdict::Stale
    } else {
        ConsentVerdict::Fresh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_vs_fresh() {
        let fresh = ConsentState {
            last_consent_ms: 1000,
            now_ms: 2000,
            timeout_ms: 5000,
        };
        assert_eq!(consent_freshness(fresh), ConsentVerdict::Fresh);
        let stale = ConsentState {
            last_consent_ms: 1000,
            now_ms: 9000,
            timeout_ms: 5000,
        };
        assert_eq!(consent_freshness(stale), ConsentVerdict::Stale);
    }
}

