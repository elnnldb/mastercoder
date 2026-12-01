//! Lab 09-01 — SM3 digest
//! Failure modes: none for empty (allowed)

use sm3::{Digest, Sm3};

pub fn sm3_digest(data: &[u8]) -> [u8; 32] {
    let out = Sm3::digest(data);
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_and_diff() {
        let a = sm3_digest(b"cv2x");
        let b = sm3_digest(b"cv2y");
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
        assert_eq!(sm3_digest(b"cv2x"), a);
    }

    #[test]
    fn empty_ok() {
        assert_eq!(sm3_digest(b"").len(), 32);
    }
}
