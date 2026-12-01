//! Lab 01-02 — signature + public-key encryption IDs
//! Failure modes: unknown-sig · unknown-enc · curve-region-mismatch

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigAlgorithm {
    EcdsaNistP256,
    EcdsaBrainpoolP256r1,
    Sm2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PkEncAlgorithm {
    EciesNistP256,
    // teaching: regional stacks may bind SM2-based enc separately
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Ieee1609,
    Etsi,
    ChinaCv2x,
}

pub fn parse_sig(id: &str) -> Result<SigAlgorithm, &'static str> {
    match id {
        "ecdsaNistP256" | "ECDSA-P256" => Ok(SigAlgorithm::EcdsaNistP256),
        "ecdsaBrainpoolP256r1" | "ECDSA-BP256" => Ok(SigAlgorithm::EcdsaBrainpoolP256r1),
        "sm2" | "SM2" => Ok(SigAlgorithm::Sm2),
        "" => Err("empty-id"),
        _ => Err("unknown-sig"),
    }
}

pub fn parse_pkenc(id: &str) -> Result<PkEncAlgorithm, &'static str> {
    match id {
        "eciesNistP256" | "ECIES-P256" => Ok(PkEncAlgorithm::EciesNistP256),
        "" => Err("empty-id"),
        _ => Err("unknown-enc"),
    }
}

pub fn sig_allowed_in(region: Region, sig: SigAlgorithm) -> Result<(), &'static str> {
    match (region, sig) {
        (Region::Ieee1609, SigAlgorithm::EcdsaNistP256) => Ok(()),
        (Region::Etsi, SigAlgorithm::EcdsaNistP256 | SigAlgorithm::EcdsaBrainpoolP256r1) => Ok(()),
        (Region::ChinaCv2x, SigAlgorithm::Sm2) => Ok(()),
        _ => Err("curve-region-mismatch"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_region() {
        assert_eq!(parse_sig("ECDSA-BP256").unwrap(), SigAlgorithm::EcdsaBrainpoolP256r1);
        assert!(sig_allowed_in(Region::Etsi, SigAlgorithm::EcdsaBrainpoolP256r1).is_ok());
        assert_eq!(
            sig_allowed_in(Region::Ieee1609, SigAlgorithm::Sm2),
            Err("curve-region-mismatch")
        );
    }

    #[test]
    fn pkenc() {
        assert!(parse_pkenc("eciesNistP256").is_ok());
        assert_eq!(parse_pkenc("rsa"), Err("unknown-enc"));
    }
}
