//! Lab 08-01 — SCT fields
//!
//! **WHY:** SCTs prove a cert was submitted to a CT log (as data fields).
//! **WORKED EXAMPLE:** Build Sct with log_id, timestamp, signature sketch bytes.
//! **HARD MODE:** Wipe; rebuild Sct alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sct {
    pub version: u8,
    pub log_id: [u8; 8],
    pub timestamp: u64,
    pub signature: Vec<u8>, // opaque sketch — not crypto verify
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SctError {
    EmptySig,
    BadVersion,
}

pub fn make_sct(version: u8, log_id: [u8; 8], timestamp: u64, signature: Vec<u8>) -> Result<Sct, SctError> {
    if version != 0 {
        return Err(SctError::BadVersion);
    }
    if signature.is_empty() {
        return Err(SctError::EmptySig);
    }
    Ok(Sct {
        version,
        log_id,
        timestamp,
        signature,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_sct() {
        let s = make_sct(0, [1, 2, 3, 4, 5, 6, 7, 8], 1_700_000_000, vec![0xAA, 0xBB]).unwrap();
        assert_eq!(s.timestamp, 1_700_000_000);
    }

    #[test]
    fn empty_sig_fails() {
        assert_eq!(
            make_sct(0, [0; 8], 1, vec![]),
            Err(SctError::EmptySig)
        );
    }
}
