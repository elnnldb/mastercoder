//! Lab 11-01 — SM4 single-block encrypt / decrypt
//! Failure modes: bad-key-len · bad-block-len

use cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use sm4::Sm4;

pub fn sm4_encrypt_block(key: &[u8], block: &[u8; 16]) -> Result<[u8; 16], &'static str> {
    if key.len() != 16 {
        return Err("bad-key-len");
    }
    let cipher = Sm4::new_from_slice(key).map_err(|_| "bad-key")?;
    let mut b = (*block).into();
    cipher.encrypt_block(&mut b);
    let mut out = [0u8; 16];
    out.copy_from_slice(&b);
    Ok(out)
}

pub fn sm4_decrypt_block(key: &[u8], block: &[u8; 16]) -> Result<[u8; 16], &'static str> {
    if key.len() != 16 {
        return Err("bad-key-len");
    }
    let cipher = Sm4::new_from_slice(key).map_err(|_| "bad-key")?;
    let mut b = (*block).into();
    cipher.decrypt_block(&mut b);
    let mut out = [0u8; 16];
    out.copy_from_slice(&b);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_block() {
        let key = [0x01u8; 16];
        let pt = *b"0123456789abcdef";
        let ct = sm4_encrypt_block(&key, &pt).unwrap();
        assert_ne!(ct, pt);
        assert_eq!(sm4_decrypt_block(&key, &ct).unwrap(), pt);
    }

    #[test]
    fn bad_key() {
        assert_eq!(sm4_encrypt_block(&[0u8; 8], &[0u8; 16]), Err("bad-key-len"));
    }
}
