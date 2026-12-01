//! Lab 08-01 — Classify bearer-only vs DPoP / mTLS constrained presentation
//! Failure modes: empty-token-type · unknown-token-type · missing-proof · missing-cert

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presentation {
    BearerOnly,
    DpopConstrained,
    MtlsConstrained,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintLevel {
    None,
    ProofOfPossession,
    CertBound,
}

pub fn parse_presentation(s: &str) -> Result<Presentation, &'static str> {
    match s.trim() {
        "bearer" | "Bearer" => Ok(Presentation::BearerOnly),
        "dpop" | "DPoP" => Ok(Presentation::DpopConstrained),
        "mtls" | "mTLS" => Ok(Presentation::MtlsConstrained),
        "" => Err("empty-token-type"),
        _ => Err("unknown-token-type"),
    }
}

pub fn constraint_level(p: Presentation) -> ConstraintLevel {
    match p {
        Presentation::BearerOnly => ConstraintLevel::None,
        Presentation::DpopConstrained => ConstraintLevel::ProofOfPossession,
        Presentation::MtlsConstrained => ConstraintLevel::CertBound,
    }
}

pub fn require_dpop_proof(has_proof: bool) -> Result<(), &'static str> {
    if has_proof {
        Ok(())
    } else {
        Err("missing-proof")
    }
}

pub fn require_mtls_cert(has_cert: bool) -> Result<(), &'static str> {
    if has_cert {
        Ok(())
    } else {
        Err("missing-cert")
    }
}

pub fn validate_presentation(
    presentation: Presentation,
    has_dpop_proof: bool,
    has_client_cert: bool,
) -> Result<ConstraintLevel, &'static str> {
    match presentation {
        Presentation::BearerOnly => Ok(ConstraintLevel::None),
        Presentation::DpopConstrained => {
            require_dpop_proof(has_dpop_proof)?;
            Ok(ConstraintLevel::ProofOfPossession)
        }
        Presentation::MtlsConstrained => {
            require_mtls_cert(has_client_cert)?;
            Ok(ConstraintLevel::CertBound)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies() {
        assert_eq!(
            parse_presentation("bearer").unwrap(),
            Presentation::BearerOnly
        );
        assert_eq!(
            constraint_level(Presentation::DpopConstrained),
            ConstraintLevel::ProofOfPossession
        );
        assert_eq!(
            constraint_level(Presentation::MtlsConstrained),
            ConstraintLevel::CertBound
        );
    }

    #[test]
    fn requires_proof_or_cert() {
        assert_eq!(
            validate_presentation(Presentation::DpopConstrained, false, false),
            Err("missing-proof")
        );
        assert_eq!(
            validate_presentation(Presentation::MtlsConstrained, false, false),
            Err("missing-cert")
        );
        assert!(validate_presentation(Presentation::DpopConstrained, true, false).is_ok());
        assert!(validate_presentation(Presentation::MtlsConstrained, false, true).is_ok());
    }

    #[test]
    fn rejects_empty_unknown() {
        assert_eq!(parse_presentation(""), Err("empty-token-type"));
        assert_eq!(parse_presentation("mac"), Err("unknown-token-type"));
    }
}
