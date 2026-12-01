//! Lab 08-01 — butterfly-style HKDF batch expansion
//! Failure modes: empty-seed · zero-batch · expand-fail

use hkdf::Hkdf;
use sha2::Sha256;

pub fn expand_batch(
    linkage_seed: &[u8],
    caterpillar: &[u8],
    batch_size: usize,
) -> Result<Vec<[u8; 32]>, &'static str> {
    if linkage_seed.is_empty() {
        return Err("empty-seed");
    }
    if batch_size == 0 {
        return Err("zero-batch");
    }
    let hk = Hkdf::<Sha256>::new(Some(linkage_seed), caterpillar);
    let mut out = Vec::with_capacity(batch_size);
    for i in 0..batch_size {
        let mut slot = [0u8; 32];
        // domain-separate index in info
        let info = [b'b', b'f', b'l', b'y', i as u8];
        hk.expand(&info, &mut slot).map_err(|_| "expand-fail")?;
        out.push(slot);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_unique_and_stable() {
        let a = expand_batch(b"link", b"cat", 4).unwrap();
        let b = expand_batch(b"link", b"cat", 4).unwrap();
        assert_eq!(a, b);
        assert_ne!(a[0], a[1]);
        assert_ne!(a[1], a[2]);
    }

    #[test]
    fn gates() {
        assert_eq!(expand_batch(b"", b"cat", 2), Err("empty-seed"));
        assert_eq!(expand_batch(b"link", b"cat", 0), Err("zero-batch"));
    }
}
