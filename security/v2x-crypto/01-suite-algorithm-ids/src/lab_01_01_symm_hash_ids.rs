//! Lab 01-01 — symmetric + hash algorithm IDs (1609.2-style catalog)
//! Failure modes: unknown-symm · unknown-hash · empty-id

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymmAlgorithm {
    Aes128Ccm,
    Sm4Cbc, // regional C-V2X teaching id
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashAlgorithm {
    Sha256,
    Sm3,
}

pub fn parse_symm(id: &str) -> Result<SymmAlgorithm, &'static str> {
    match id {
        "aes128Ccm" | "AES-128-CCM" | "1" => Ok(SymmAlgorithm::Aes128Ccm),
        "sm4Cbc" | "SM4-CBC" => Ok(SymmAlgorithm::Sm4Cbc),
        "" => Err("empty-id"),
        _ => Err("unknown-symm"),
    }
}

pub fn parse_hash(id: &str) -> Result<HashAlgorithm, &'static str> {
    match id {
        "sha256" | "SHA-256" | "0" => Ok(HashAlgorithm::Sha256),
        "sm3" | "SM3" => Ok(HashAlgorithm::Sm3),
        "" => Err("empty-id"),
        _ => Err("unknown-hash"),
    }
}

pub fn suite_compatible(symm: SymmAlgorithm, hash: HashAlgorithm) -> Result<(), &'static str> {
    match (symm, hash) {
        (SymmAlgorithm::Aes128Ccm, HashAlgorithm::Sha256) => Ok(()),
        (SymmAlgorithm::Sm4Cbc, HashAlgorithm::Sm3) => Ok(()),
        _ => Err("suite-mismatch"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_known() {
        assert_eq!(parse_symm("aes128Ccm").unwrap(), SymmAlgorithm::Aes128Ccm);
        assert_eq!(parse_hash("SM3").unwrap(), HashAlgorithm::Sm3);
    }

    #[test]
    fn reject_unknown() {
        assert_eq!(parse_symm("chacha20"), Err("unknown-symm"));
        assert_eq!(parse_hash(""), Err("empty-id"));
    }

    #[test]
    fn compatible_suites() {
        assert!(suite_compatible(SymmAlgorithm::Aes128Ccm, HashAlgorithm::Sha256).is_ok());
        assert_eq!(
            suite_compatible(SymmAlgorithm::Aes128Ccm, HashAlgorithm::Sm3),
            Err("suite-mismatch")
        );
    }
}
