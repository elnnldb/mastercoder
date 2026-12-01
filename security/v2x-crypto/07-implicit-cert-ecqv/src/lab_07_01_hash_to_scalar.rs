//! Lab 07-01 — hash cert data to ECQV challenge scalar e
//! Failure modes: empty-cert-data

use p256::{elliptic_curve::ops::Reduce, Scalar, U256};
use sha2::{Digest, Sha256};

pub fn hash_to_scalar(cert_data: &[u8]) -> Result<Scalar, &'static str> {
    if cert_data.is_empty() {
        return Err("empty-cert-data");
    }
    let digest = Sha256::digest(cert_data);
    Ok(Scalar::reduce(U256::from_be_slice(&digest)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let a = hash_to_scalar(b"implicit-cert-bytes").unwrap();
        let b = hash_to_scalar(b"implicit-cert-bytes").unwrap();
        assert_eq!(a, b);
        assert_ne!(hash_to_scalar(b"other").unwrap(), a);
    }

    #[test]
    fn empty_rejected() {
        assert_eq!(hash_to_scalar(b""), Err("empty-cert-data"));
    }
}
