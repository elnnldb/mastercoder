//! Lab 03-02 — CMAC verify with optional truncation
//! Failure modes: tag-mismatch · bad-trunc-len · truncate-too-short

use crate::lab_03_01_cmac_tag::aes_cmac;

pub fn verify_cmac(
    key: &[u8],
    message: &[u8],
    presented: &[u8],
    truncate_to: Option<usize>,
) -> Result<(), &'static str> {
    let full = aes_cmac(key, message)?;
    let expected = match truncate_to {
        None => full.as_slice(),
        Some(n) => {
            if n == 0 || n > 16 {
                return Err("bad-trunc-len");
            }
            if n < 8 {
                return Err("truncate-too-short");
            }
            &full[..n]
        }
    };
    if presented.len() != expected.len() {
        return Err("tag-mismatch");
    }
    // Constant-time-ish compare for teaching (subtle::ConstantTimeEq preferred in prod).
    let mut diff = 0u8;
    for (a, b) in presented.iter().zip(expected.iter()) {
        diff |= a ^ b;
    }
    if diff != 0 {
        Err("tag-mismatch")
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_verify() {
        let k = [0xAAu8; 16];
        let tag = crate::lab_03_01_cmac_tag::aes_cmac(&k, b"msg").unwrap();
        assert!(verify_cmac(&k, b"msg", &tag, None).is_ok());
        assert_eq!(verify_cmac(&k, b"msg", &[0u8; 16], None), Err("tag-mismatch"));
    }

    #[test]
    fn truncated_verify() {
        let k = [0xAAu8; 16];
        let tag = crate::lab_03_01_cmac_tag::aes_cmac(&k, b"msg").unwrap();
        assert!(verify_cmac(&k, b"msg", &tag[..8], Some(8)).is_ok());
        assert_eq!(verify_cmac(&k, b"msg", &tag[..4], Some(4)), Err("truncate-too-short"));
    }
}
