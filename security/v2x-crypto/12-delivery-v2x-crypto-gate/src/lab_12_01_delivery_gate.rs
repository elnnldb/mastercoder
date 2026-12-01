//! Lab 12-01 — delivery suite gate
//! Failure modes: suite-mismatch · region-blocked · empty-suite

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Ieee1609,
    Etsi,
    ChinaCv2x,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algo {
    Aes128Ccm,
    AesCmac,
    EciesP256,
    EcdsaP256,
    EcdsaBrainpoolP256r1,
    EcqvReconstruct,
    ButterflyExpand,
    Sm2,
    Sm3,
    Sm4,
}

pub fn allowed(region: Region, algo: Algo) -> Result<(), &'static str> {
    match (region, algo) {
        (
            Region::Ieee1609,
            Algo::Aes128Ccm
            | Algo::AesCmac
            | Algo::EciesP256
            | Algo::EcdsaP256
            | Algo::EcqvReconstruct
            | Algo::ButterflyExpand,
        ) => Ok(()),
        (
            Region::Etsi,
            Algo::Aes128Ccm
            | Algo::AesCmac
            | Algo::EciesP256
            | Algo::EcdsaP256
            | Algo::EcdsaBrainpoolP256r1
            | Algo::EcqvReconstruct
            | Algo::ButterflyExpand,
        ) => Ok(()),
        (Region::ChinaCv2x, Algo::Sm2 | Algo::Sm3 | Algo::Sm4) => Ok(()),
        _ => Err("region-blocked"),
    }
}

pub fn parse_suite(s: &str) -> Result<(Region, Algo), &'static str> {
    if s.is_empty() {
        return Err("empty-suite");
    }
    let (r, a) = s.split_once('/').ok_or("suite-mismatch")?;
    let region = match r {
        "ieee" => Region::Ieee1609,
        "etsi" => Region::Etsi,
        "cv2x" => Region::ChinaCv2x,
        _ => return Err("suite-mismatch"),
    };
    let algo = match a {
        "aes-ccm" => Algo::Aes128Ccm,
        "aes-cmac" => Algo::AesCmac,
        "ecies" => Algo::EciesP256,
        "ecdsa-p256" => Algo::EcdsaP256,
        "ecdsa-bp256" => Algo::EcdsaBrainpoolP256r1,
        "ecqv" => Algo::EcqvReconstruct,
        "butterfly" => Algo::ButterflyExpand,
        "sm2" => Algo::Sm2,
        "sm3" => Algo::Sm3,
        "sm4" => Algo::Sm4,
        _ => return Err("suite-mismatch"),
    };
    allowed(region, algo)?;
    Ok((region, algo))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ieee_and_cv2x() {
        assert!(parse_suite("ieee/aes-ccm").is_ok());
        assert!(parse_suite("etsi/ecdsa-bp256").is_ok());
        assert!(parse_suite("cv2x/sm2").is_ok());
        assert_eq!(parse_suite("ieee/sm2"), Err("region-blocked"));
        assert_eq!(parse_suite(""), Err("empty-suite"));
    }
}
