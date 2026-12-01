//! Lab 09-01 — Wrap key to opaque blob
//!
//! **WHY:** Wrap exports key material only under another key — as opaque bytes.
//! **WORKED EXAMPLE:** wrap returns WrappedBlob; no clear key in output.
//! **HARD MODE:** Wipe; rebuild wrap from wrapping_key_id + handle alone.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedBlob {
    pub wrapping_key_id: String,
    pub opaque: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WrapError {
    EmptyWrappingKey,
    ZeroHandle,
}

/// Teaching wrap: opaque = wrapping_key_id || handle bytes (NOT real crypto).
pub fn wrap(wrapping_key_id: &str, key: Handle) -> Result<WrappedBlob, WrapError> {
    if wrapping_key_id.trim().is_empty() {
        return Err(WrapError::EmptyWrappingKey);
    }
    if key.0 == 0 {
        return Err(WrapError::ZeroHandle);
    }
    let mut opaque = wrapping_key_id.as_bytes().to_vec();
    opaque.push(0);
    opaque.extend_from_slice(&key.0.to_be_bytes());
    Ok(WrappedBlob {
        wrapping_key_id: wrapping_key_id.into(),
        opaque,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_produces_opaque() {
        let b = wrap("kek-1", Handle(42)).unwrap();
        assert_eq!(b.wrapping_key_id, "kek-1");
        assert!(!b.opaque.is_empty());
        // opaque must not be a UTF-8 "clear key" dump of a password-like string alone
        assert!(b.opaque.contains(&0));
    }
}
