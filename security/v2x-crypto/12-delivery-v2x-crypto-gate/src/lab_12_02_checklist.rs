//! Lab 12-02 — coverage checklist for required V2X crypto algos

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequiredAlgo {
    Aes128Ccm,
    AesCmac,
    Ecies1609,
    EcdsaP256,
    BrainpoolP256r1,
    ImplicitEcqv,
    ButterflyExpand,
    Sm3,
    Sm2,
    Sm4,
}

pub const REQUIRED: &[RequiredAlgo] = &[
    RequiredAlgo::Aes128Ccm,
    RequiredAlgo::AesCmac,
    RequiredAlgo::Ecies1609,
    RequiredAlgo::EcdsaP256,
    RequiredAlgo::BrainpoolP256r1,
    RequiredAlgo::ImplicitEcqv,
    RequiredAlgo::ButterflyExpand,
    RequiredAlgo::Sm3,
    RequiredAlgo::Sm2,
    RequiredAlgo::Sm4,
];

pub fn coverage_complete(implemented: &[RequiredAlgo]) -> Result<(), Vec<RequiredAlgo>> {
    let missing: Vec<_> = REQUIRED
        .iter()
        .copied()
        .filter(|r| !implemented.contains(r))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_required_present() {
        assert!(coverage_complete(REQUIRED).is_ok());
        assert!(coverage_complete(&REQUIRED[..3]).is_err());
    }
}
