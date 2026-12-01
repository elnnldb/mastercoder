//! Lab 00-01 — IP kinds vs AI outputs
//!
//! **WHY:** Teams confuse copyright, patent, trade secret, and trademark when shipping AI outputs.
//! **WORKED EXAMPLE:** Classify a claim kind and whether AI-assisted output inherits that right as data.
//! **HARD MODE:** Wipe; rebuild IpKind + claim_kind_for mapping.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpKind {
    Copyright,
    Patent,
    TradeSecret,
    Trademark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiOutputClaim {
    ExpressiveText,
    InventiveProcessClaim,
    ConfidentialFormula,
    BrandNameOrLogo,
}

pub fn claim_kind_for(claim: AiOutputClaim) -> IpKind {
    match claim {
        AiOutputClaim::ExpressiveText => IpKind::Copyright,
        AiOutputClaim::InventiveProcessClaim => IpKind::Patent,
        AiOutputClaim::ConfidentialFormula => IpKind::TradeSecret,
        AiOutputClaim::BrandNameOrLogo => IpKind::Trademark,
    }
}

pub fn human_authorship_still_matters(kind: IpKind) -> bool {
    matches!(kind, IpKind::Copyright | IpKind::Patent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_claims_to_kinds() {
        assert_eq!(claim_kind_for(AiOutputClaim::ExpressiveText), IpKind::Copyright);
        assert_eq!(claim_kind_for(AiOutputClaim::InventiveProcessClaim), IpKind::Patent);
        assert_eq!(claim_kind_for(AiOutputClaim::ConfidentialFormula), IpKind::TradeSecret);
        assert_eq!(claim_kind_for(AiOutputClaim::BrandNameOrLogo), IpKind::Trademark);
    }

    #[test]
    fn authorship_flags() {
        assert!(human_authorship_still_matters(IpKind::Copyright));
        assert!(!human_authorship_still_matters(IpKind::Trademark));
    }
}
