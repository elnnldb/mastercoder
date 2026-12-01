//! Lab 09-02 — Unwrap blob to handle (no extract)
//!
//! **WHY:** Unwrap restores a key *handle* inside the HSM — never clear bytes to the app.
//! **WORKED EXAMPLE:** unwrap returns Handle from WrappedBlob format.
//! **HARD MODE:** Wipe; rebuild unwrap matching wrap format; no clear key API.
//! DEFENSIVE / CORRECT-USE ONLY — no key extraction, side-channel exploits, or HSM/SE bypass.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedBlob {
    pub wrapping_key_id: String,
    pub opaque: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnwrapError {
    BadFormat,
    KeyMismatch,
}

pub fn unwrap_to_handle(wrapping_key_id: &str, blob: &WrappedBlob) -> Result<Handle, UnwrapError> {
    if blob.wrapping_key_id != wrapping_key_id {
        return Err(UnwrapError::KeyMismatch);
    }
    let parts: Vec<&[u8]> = blob.opaque.splitn(2, |b| *b == 0).collect();
    if parts.len() != 2 || parts[1].len() != 8 {
        return Err(UnwrapError::BadFormat);
    }
    let mut buf = [0u8; 8];
    buf.copy_from_slice(parts[1]);
    Ok(Handle(u64::from_be_bytes(buf)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwrap_roundtrip_handle() {
        let mut opaque = b"kek-1".to_vec();
        opaque.push(0);
        opaque.extend_from_slice(&99u64.to_be_bytes());
        let blob = WrappedBlob {
            wrapping_key_id: "kek-1".into(),
            opaque,
        };
        assert_eq!(unwrap_to_handle("kek-1", &blob).unwrap(), Handle(99));
    }

    #[test]
    fn mismatch_wrapping_key() {
        let blob = WrappedBlob {
            wrapping_key_id: "kek-1".into(),
            opaque: vec![1, 2, 3],
        };
        assert_eq!(
            unwrap_to_handle("other", &blob),
            Err(UnwrapError::KeyMismatch)
        );
    }
}
