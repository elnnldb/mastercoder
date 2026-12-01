//! Lab 07-02 — ECQV reconstruct Pu = e·Qu + Pca
//! Failure modes: bad-qu · bad-pca · identity-point

use elliptic_curve::sec1::ToEncodedPoint;
use elliptic_curve::Group;
use p256::{AffinePoint, ProjectivePoint, PublicKey, SecretKey};
use rand_core::OsRng;

use crate::lab_07_01_hash_to_scalar::hash_to_scalar;

#[derive(Debug, Clone)]
pub struct ImplicitParts {
    pub qu_sec1: Vec<u8>,
    pub pca_sec1: Vec<u8>,
    pub cert_data: Vec<u8>,
}

pub fn reconstruct_public(parts: &ImplicitParts) -> Result<Vec<u8>, &'static str> {
    let qu = PublicKey::from_sec1_bytes(&parts.qu_sec1).map_err(|_| "bad-qu")?;
    let pca = PublicKey::from_sec1_bytes(&parts.pca_sec1).map_err(|_| "bad-pca")?;
    let e = hash_to_scalar(&parts.cert_data)?;
    let pu = (ProjectivePoint::from(*qu.as_affine()) * e)
        + ProjectivePoint::from(*pca.as_affine());
    if bool::from(Group::is_identity(&pu)) {
        return Err("identity-point");
    }
    let aff: AffinePoint = pu.to_affine();
    Ok(aff.to_encoded_point(false).as_bytes().to_vec())
}

/// Teaching helper: build Qu/Pca fixtures (not a CA issuance protocol).
pub fn fixture_parts(cert_data: &[u8]) -> ImplicitParts {
    let qu_sk = SecretKey::random(&mut OsRng);
    let pca_sk = SecretKey::random(&mut OsRng);
    ImplicitParts {
        qu_sec1: qu_sk.public_key().to_encoded_point(false).as_bytes().to_vec(),
        pca_sec1: pca_sk.public_key().to_encoded_point(false).as_bytes().to_vec(),
        cert_data: cert_data.to_vec(),
    }
}

pub fn same_reconstruct(a: &[u8], b: &[u8]) -> bool {
    a == b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconstruct_stable() {
        let parts = fixture_parts(b"tbs-implicit");
        let p1 = reconstruct_public(&parts).unwrap();
        let p2 = reconstruct_public(&parts).unwrap();
        assert!(same_reconstruct(&p1, &p2));
        assert_eq!(p1[0], 0x04); // uncompressed SEC1
    }

    #[test]
    fn cert_data_changes_point() {
        let mut parts = fixture_parts(b"cert-a");
        let pa = reconstruct_public(&parts).unwrap();
        parts.cert_data = b"cert-b".to_vec();
        let pb = reconstruct_public(&parts).unwrap();
        assert_ne!(pa, pb);
    }

    #[test]
    fn bad_points() {
        let parts = ImplicitParts {
            qu_sec1: vec![1, 2, 3],
            pca_sec1: fixture_parts(b"x").pca_sec1,
            cert_data: b"x".to_vec(),
        };
        assert_eq!(reconstruct_public(&parts), Err("bad-qu"));
    }
}
