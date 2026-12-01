//! Lab 09-02 — Refuse plaintext without key
//!
//! **WHY:** Opaque TLS fragments are not HTTP — do not decode without keys.
//! **WORKED EXAMPLE:** `try_plaintext` requires authorized key handle.
//! **HARD MODE:** Wipe; rebuild gate.
//! AUTHORIZED LAB ONLY — no MITM; header-only unless key provided.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyHandle {
    pub authorized_lab_only: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaintextError {
    NoKey,
    KeyNotAuthorized,
}

pub fn try_plaintext<'a>(
    fragment: &'a [u8],
    key: Option<&KeyHandle>,
) -> Result<&'a [u8], PlaintextError> {
    let Some(k) = key else {
        return Err(PlaintextError::NoKey);
    };
    if !k.authorized_lab_only {
        return Err(PlaintextError::KeyNotAuthorized);
    }
    // Lab façade: with authorized key handle, fragment is treated as already
    // "decryptable fixture bytes" — real TLS crypto is out of scope here.
    Ok(fragment)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_without_authorized_key() {
        let frag = b"not-http";
        assert_eq!(try_plaintext(frag, None), Err(PlaintextError::NoKey));
        assert_eq!(
            try_plaintext(frag, Some(&KeyHandle { authorized_lab_only: false })),
            Err(PlaintextError::KeyNotAuthorized)
        );
        assert_eq!(
            try_plaintext(frag, Some(&KeyHandle { authorized_lab_only: true })),
            Ok(&frag[..])
        );
    }
}
