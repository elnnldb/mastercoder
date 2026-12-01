//! Lab 14-01 — consent timer
//!
//! **WHY:** ICE consent freshness uses periodic consent checks.
//! **WORKED EXAMPLE:** Track last consent timestamp.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsentState {
    pub last_consent_ms: u64,
    pub now_ms: u64,
    pub timeout_ms: u64,
}

pub fn consent_age_ms(c: ConsentState) -> u64 {
    c.now_ms.saturating_sub(c.last_consent_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age() {
        let c = ConsentState {
            last_consent_ms: 1000,
            now_ms: 4000,
            timeout_ms: 5000,
        };
        assert_eq!(consent_age_ms(c), 3000);
    }
}

