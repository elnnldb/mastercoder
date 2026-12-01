//! Lab 06-01 — BrainpoolP256r1 keygen + OID gate
//! Failure modes: curve-unavailable · oid-mismatch

use openssl::ec::{EcGroup, EcKey};
use openssl::nid::Nid;

/// ISO/ITU OID for brainpoolP256r1: 1.3.36.3.3.2.8.1.1.7
pub const BRAINPOOL_P256R1_OID: &str = "1.3.36.3.3.2.8.1.1.7";
pub const NIST_P256_OID: &str = "1.2.840.10045.3.1.7";

pub fn require_brainpool_oid(oid: &str) -> Result<(), &'static str> {
    if oid == BRAINPOOL_P256R1_OID {
        Ok(())
    } else if oid == NIST_P256_OID {
        Err("oid-mismatch")
    } else if oid.is_empty() {
        Err("empty-oid")
    } else {
        Err("oid-mismatch")
    }
}

pub fn generate_brainpool_p256r1() -> Result<EcKey<openssl::pkey::Private>, &'static str> {
    let group = EcGroup::from_curve_name(Nid::BRAINPOOL_P256R1).map_err(|_| "curve-unavailable")?;
    EcKey::generate(&group).map_err(|_| "keygen-fail")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oid_gate() {
        assert!(require_brainpool_oid(BRAINPOOL_P256R1_OID).is_ok());
        assert_eq!(require_brainpool_oid(NIST_P256_OID), Err("oid-mismatch"));
    }

    #[test]
    fn keygen() {
        let key = generate_brainpool_p256r1().unwrap();
        assert!(key.check_key().is_ok());
    }
}
