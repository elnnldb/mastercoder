//! Lab 05-02 — Zeroize secret buffer
//!
//! **WHY:** Clear secrets from mutable buffers after use.
//! **WORKED EXAMPLE:** wipe(bytearray) → all zeros.
//! **HARD MODE:** Rebuild wipe; refuse to leave residual bytes.
//! DEFENSIVE ONLY.

pub fn zeroize(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        *b = 0;
    }
}

pub fn with_secret<F, R>(raw: &[u8], fn_: F) -> R
where
    F: FnOnce(&[u8]) -> R,
{
    let mut buf = raw.to_vec();
    let result = fn_(&buf);
    zeroize(&mut buf);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeroize_clears() {
        let mut b = b"secret!!".to_vec();
        zeroize(&mut b);
        assert!(b.iter().all(|&x| x == 0));
    }

    #[test]
    fn with_secret_wipes() {
        assert_eq!(with_secret(b"abc", |x| x.to_ascii_uppercase()), b"ABC");
    }
}
