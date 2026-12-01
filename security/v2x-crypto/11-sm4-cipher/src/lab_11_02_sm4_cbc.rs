//! Lab 11-02 — SM4-CBC teaching seal (PKCS7 pad)
//! Failure modes: bad-key-len · bad-iv-len · decrypt-fail

use cbc::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use sm4::Sm4;

type Sm4CbcEnc = cbc::Encryptor<Sm4>;
type Sm4CbcDec = cbc::Decryptor<Sm4>;

pub fn sm4_cbc_seal(key: &[u8], iv: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, &'static str> {
    if key.len() != 16 {
        return Err("bad-key-len");
    }
    if iv.len() != 16 {
        return Err("bad-iv-len");
    }
    let mut buf = vec![0u8; plaintext.len() + 16];
    buf[..plaintext.len()].copy_from_slice(plaintext);
    let enc = Sm4CbcEnc::new_from_slices(key, iv).map_err(|_| "bad-key")?;
    let ct = enc
        .encrypt_padded_mut::<Pkcs7>(&mut buf, plaintext.len())
        .map_err(|_| "seal-fail")?;
    Ok(ct.to_vec())
}

pub fn sm4_cbc_open(key: &[u8], iv: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, &'static str> {
    if key.len() != 16 {
        return Err("bad-key-len");
    }
    if iv.len() != 16 {
        return Err("bad-iv-len");
    }
    let mut buf = ciphertext.to_vec();
    let dec = Sm4CbcDec::new_from_slices(key, iv).map_err(|_| "bad-key")?;
    let pt = dec
        .decrypt_padded_mut::<Pkcs7>(&mut buf)
        .map_err(|_| "decrypt-fail")?;
    Ok(pt.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cbc_roundtrip() {
        let key = [0x42u8; 16];
        let iv = [0x07u8; 16];
        let ct = sm4_cbc_seal(&key, &iv, b"hello-cv2x-payload").unwrap();
        let pt = sm4_cbc_open(&key, &iv, &ct).unwrap();
        assert_eq!(pt, b"hello-cv2x-payload");
    }

    #[test]
    fn wrong_iv_or_key() {
        let key = [0x42u8; 16];
        let iv = [0x07u8; 16];
        let ct = sm4_cbc_seal(&key, &iv, b"data-payload-xyz").unwrap();
        // Wrong IV: CBC has no authenticity — plaintext must not match.
        let wrong_iv = sm4_cbc_open(&key, &[0x08u8; 16], &ct);
        assert!(wrong_iv.is_err() || wrong_iv.unwrap() != b"data-payload-xyz");
        let mut bad_ct = ct.clone();
        bad_ct[0] ^= 0xff;
        // Tampered final block often breaks PKCS7; either fail or != plaintext.
        let tampered = sm4_cbc_open(&key, &iv, &bad_ct);
        assert!(tampered.is_err() || tampered.unwrap() != b"data-payload-xyz");
        assert_eq!(sm4_cbc_seal(&[0u8; 8], &iv, b"x"), Err("bad-key-len"));
        assert_eq!(sm4_cbc_open(&key, &[0u8; 8], &ct), Err("bad-iv-len"));
    }
}
