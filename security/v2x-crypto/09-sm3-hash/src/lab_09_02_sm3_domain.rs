//! Lab 09-02 — SM3 domain-separated digests for C-V2X contexts
//! Failure modes: empty-label

use crate::lab_09_01_sm3_digest::sm3_digest;

pub fn sm3_labeled(label: &[u8], data: &[u8]) -> Result<[u8; 32], &'static str> {
    if label.is_empty() {
        return Err("empty-label");
    }
    let mut buf = Vec::with_capacity(label.len() + 1 + data.len());
    buf.extend_from_slice(label);
    buf.push(0);
    buf.extend_from_slice(data);
    Ok(sm3_digest(&buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_separate() {
        let a = sm3_labeled(b"cert", b"body").unwrap();
        let b = sm3_labeled(b"msg", b"body").unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn empty_label() {
        assert_eq!(sm3_labeled(b"", b"x"), Err("empty-label"));
    }
}
