//! Lab 03-01 — AES-CMAC tag (RFC 4493 style)
//! Failure modes: bad-key-len · empty-msg-ok

use aes::Aes128;
use cmac::{Cmac, Mac};

pub fn aes_cmac(key: &[u8], message: &[u8]) -> Result<[u8; 16], &'static str> {
    if key.len() != 16 {
        return Err("bad-key-len");
    }
    let mut mac = <Cmac<Aes128> as Mac>::new_from_slice(key).map_err(|_| "bad-key")?;
    mac.update(message);
    let tag = mac.finalize().into_bytes();
    let mut out = [0u8; 16];
    out.copy_from_slice(&tag);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_tag() {
        let k = [0x2bu8; 16];
        let t1 = aes_cmac(&k, b"v2x-cmac").unwrap();
        let t2 = aes_cmac(&k, b"v2x-cmac").unwrap();
        assert_eq!(t1, t2);
        assert_ne!(aes_cmac(&k, b"other").unwrap(), t1);
    }

    #[test]
    fn empty_message_ok() {
        assert!(aes_cmac(&[0u8; 16], b"").is_ok());
    }

    #[test]
    fn bad_key() {
        assert_eq!(aes_cmac(&[0u8; 8], b"x"), Err("bad-key-len"));
    }
}
