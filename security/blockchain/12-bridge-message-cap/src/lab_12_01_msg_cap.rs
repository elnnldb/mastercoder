//! Lab 12-01 — bridge message payload size cap
//!
//! **WHY:** Cross-chain bridge messages with unbounded payloads DoS the
//! verifier. Enforce hard byte caps and non-empty payloads fail closed.
//! **WORKED EXAMPLE:** max=64; payload len 10 → Ok; len 0 → Empty; len 65 → TooLarge.
//! **HARD MODE:** Wipe; rebuild `BridgeMsg::validate`.
//! DEFENSIVE LAB — no real bridge / no mainnet contracts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MsgCapErr {
    EmptyPayload,
    TooLarge { len: usize, max: usize },
    ZeroMax,
    EmptySource,
    EmptyDest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeMsg {
    pub source_chain: String,
    pub dest_chain: String,
    pub payload: Vec<u8>,
    pub sequence: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MsgPolicy {
    pub max_payload: usize,
}

impl MsgPolicy {
    pub fn new(max_payload: usize) -> Result<Self, MsgCapErr> {
        if max_payload == 0 {
            return Err(MsgCapErr::ZeroMax);
        }
        Ok(Self { max_payload })
    }

    pub fn validate(&self, msg: &BridgeMsg) -> Result<(), MsgCapErr> {
        if msg.source_chain.trim().is_empty() {
            return Err(MsgCapErr::EmptySource);
        }
        if msg.dest_chain.trim().is_empty() {
            return Err(MsgCapErr::EmptyDest);
        }
        if msg.payload.is_empty() {
            return Err(MsgCapErr::EmptyPayload);
        }
        if msg.payload.len() > self.max_payload {
            return Err(MsgCapErr::TooLarge {
                len: msg.payload.len(),
                max: self.max_payload,
            });
        }
        Ok(())
    }
}

/// Legacy façade.
pub fn msg_ok(len: usize, max: usize) -> bool {
    len > 0 && max > 0 && len <= max
}

pub fn capped_copy(payload: &[u8], max: usize) -> Result<Vec<u8>, MsgCapErr> {
    if max == 0 {
        return Err(MsgCapErr::ZeroMax);
    }
    if payload.is_empty() {
        return Err(MsgCapErr::EmptyPayload);
    }
    if payload.len() > max {
        return Err(MsgCapErr::TooLarge {
            len: payload.len(),
            max,
        });
    }
    Ok(payload.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(src: &str, dst: &str, payload: &[u8], seq: u64) -> BridgeMsg {
        BridgeMsg {
            source_chain: src.into(),
            dest_chain: dst.into(),
            payload: payload.to_vec(),
            sequence: seq,
        }
    }

    #[test]
    fn accepts_within_cap() {
        let p = MsgPolicy::new(64).unwrap();
        p.validate(&msg("test", "regtest", b"hello", 1)).unwrap();
        assert!(msg_ok(10, 100));
        assert_eq!(capped_copy(b"ab", 8).unwrap(), b"ab");
    }

    #[test]
    fn rejects_empty_too_large_zero_max() {
        assert_eq!(MsgPolicy::new(0), Err(MsgCapErr::ZeroMax));
        let p = MsgPolicy::new(4).unwrap();
        assert_eq!(
            p.validate(&msg("a", "b", b"", 1)),
            Err(MsgCapErr::EmptyPayload)
        );
        assert_eq!(
            p.validate(&msg("a", "b", b"12345", 1)),
            Err(MsgCapErr::TooLarge { len: 5, max: 4 })
        );
        assert!(!msg_ok(200, 100));
        assert!(!msg_ok(0, 100));
    }

    #[test]
    fn rejects_empty_chain_ids() {
        let p = MsgPolicy::new(16).unwrap();
        assert_eq!(
            p.validate(&msg("", "b", b"x", 1)),
            Err(MsgCapErr::EmptySource)
        );
        assert_eq!(
            p.validate(&msg("a", "  ", b"x", 1)),
            Err(MsgCapErr::EmptyDest)
        );
    }
}
