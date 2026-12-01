//! Lab 11-01 — Seal plaintext + key_id
//!
//! **WHY:** Egress encrypt must bind ciphertext to a key identifier.
//! **WORKED EXAMPLE:** Teaching AEAD = XOR body + truncated tag over aad|ct.
//! **HARD MODE:** Wipe; rebuild `seal`.
//! AUTHORIZED LAB ONLY — FIDELITY sketch; not NIST AES-GCM wire format.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    pub key_id: String,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
    pub tag: [u8; 8],
}

fn xor_keystream(key: &[u8], nonce: &[u8], data: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % key.len()] ^ nonce[i % nonce.len()])
        .collect()
}

fn tag8(key: &[u8], aad: &[u8], ciphertext: &[u8]) -> [u8; 8] {
    let mut t = [0u8; 8];
    for (i, b) in aad.iter().chain(ciphertext.iter()).enumerate() {
        t[i % 8] ^= b.wrapping_add(key[i % key.len()]);
    }
    t
}

pub fn seal(key_id: &str, key: &[u8], nonce: &[u8], aad: &[u8], plaintext: &[u8]) -> Sealed {
    let ciphertext = xor_keystream(key, nonce, plaintext);
    let tag = tag8(key, aad, &ciphertext);
    Sealed {
        key_id: key_id.into(),
        nonce: nonce.to_vec(),
        ciphertext,
        tag,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seals_with_key_id() {
        let s = seal("kid-1", b"k".repeat(16).as_slice(), b"nonce-12byte", b"aad", b"hi");
        assert_eq!(s.key_id, "kid-1");
        assert_ne!(s.ciphertext, b"hi");
        assert_eq!(s.tag.len(), 8);
    }
}
