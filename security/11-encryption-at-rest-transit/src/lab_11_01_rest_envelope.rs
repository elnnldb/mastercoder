//! Lab 11-01 — At-rest envelope seal sketch
//!
//! **WHY:** Encrypt data with DEK; wrap DEK with KEK (envelope).
//! **WORKED EXAMPLE:** seal → (wrapped_dek, ciphertext); open reverses.
//! **HARD MODE:** Rebuild envelope; teaching XOR labeled NOT FOR PROD.
//! NOT FOR PRODUCTION — teaching sketch only.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone)]
pub struct Envelope {
    pub wrapped_dek: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

fn xor(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, d)| d ^ key[i % key.len()])
        .collect()
}

pub fn seal(plaintext: &[u8], kek: &[u8]) -> Envelope {
    let mut dek = [0u8; 16];
    getrandom::getrandom(&mut dek).expect("rng");
    Envelope {
        wrapped_dek: xor(&dek, kek),
        ciphertext: xor(plaintext, &dek),
    }
}

pub fn open_envelope(env: &Envelope, kek: &[u8]) -> Vec<u8> {
    let dek = xor(&env.wrapped_dek, kek);
    xor(&env.ciphertext, &dek)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let kek = b"0123456789abcdef";
        let env = seal(b"sensitive-data", kek);
        assert_eq!(open_envelope(&env, kek), b"sensitive-data");
        assert_ne!(env.ciphertext, b"sensitive-data");
    }
}
