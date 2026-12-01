//! Lab 04-01 — fingerprint fields
//!
//! **WHY:** DTLS-SRTP policy uses certificate fingerprint fields (a=fingerprint).
//! **WORKED EXAMPLE:** Parse algorithm + value — no crypto forge.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint {
    pub algorithm: String,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpError {
    Empty,
    BadAlgo,
}

pub fn parse_fingerprint(algo: &str, value: &str) -> Result<Fingerprint, FpError> {
    if value.is_empty() {
        return Err(FpError::Empty);
    }
    let a = algo.to_ascii_lowercase();
    if a != "sha-256" && a != "sha-1" {
        return Err(FpError::BadAlgo);
    }
    Ok(Fingerprint {
        algorithm: a,
        value: value.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ok() {
        let f = parse_fingerprint("sha-256", "AA:BB").unwrap();
        assert_eq!(f.algorithm, "sha-256");
    }

    #[test]
    fn rejects() {
        assert_eq!(parse_fingerprint("md5", "x"), Err(FpError::BadAlgo));
        assert_eq!(parse_fingerprint("sha-256", ""), Err(FpError::Empty));
    }
}

