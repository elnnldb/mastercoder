//! Lab 17-02 — Pick encoding rule for a use-case
//!
//! **WHY:** Wrong rule → broken signatures or wasted bandwidth.
//! **WORKED EXAMPLE:** PKI → DER; 3GPP → PER/UPER; ITS/V2X → COER; debug → XER.
//! **HARD MODE:** Rebuild helper; keep policy table explicit in code.

use crate::lab_17_01_rules_catalog::EncodingRule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UseCase {
    PkiSignatures,
    Cellular3gpp,
    ItsV2x,
    HumanDebugXml,
    HumanDebugJson,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleChoice {
    pub primary: EncodingRule,
    pub alternates: Vec<EncodingRule>,
    pub rationale: &'static str,
}

pub fn pick_rule(use_case: UseCase) -> RuleChoice {
    match use_case {
        UseCase::PkiSignatures => RuleChoice {
            primary: EncodingRule::Der,
            alternates: vec![],
            rationale: "RFC 5280 / CMS require unique TLV encodings for hashing",
        },
        UseCase::Cellular3gpp => RuleChoice {
            primary: EncodingRule::Uper,
            alternates: vec![EncodingRule::Per],
            rationale: "3GPP ASN.1 codecs favor packed PER/UPER for air-interface size",
        },
        UseCase::ItsV2x => RuleChoice {
            primary: EncodingRule::Coer,
            alternates: vec![EncodingRule::Oer],
            rationale: "IEEE 1609 / ISO ITS stacks commonly use canonical OER",
        },
        UseCase::HumanDebugXml => RuleChoice {
            primary: EncodingRule::Xer,
            alternates: vec![],
            rationale: "XER (X.693) for readable XML dumps",
        },
        UseCase::HumanDebugJson => RuleChoice {
            primary: EncodingRule::Jer,
            alternates: vec![],
            rationale: "JER (X.697) for JSON tooling",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pki_der() {
        let c = pick_rule(UseCase::PkiSignatures);
        assert_eq!(c.primary, EncodingRule::Der);
    }

    #[test]
    fn cellular_packed() {
        let c = pick_rule(UseCase::Cellular3gpp);
        assert!(matches!(
            c.primary,
            EncodingRule::Per | EncodingRule::Uper
        ));
        assert!(
            c.alternates.contains(&EncodingRule::Per)
                || c.alternates.contains(&EncodingRule::Uper)
                || matches!(c.primary, EncodingRule::Per | EncodingRule::Uper)
        );
    }

    #[test]
    fn its_coer() {
        let c = pick_rule(UseCase::ItsV2x);
        assert_eq!(c.primary, EncodingRule::Coer);
    }

    #[test]
    fn debug_xer_jer() {
        assert_eq!(
            pick_rule(UseCase::HumanDebugXml).primary,
            EncodingRule::Xer
        );
        assert_eq!(
            pick_rule(UseCase::HumanDebugJson).primary,
            EncodingRule::Jer
        );
    }
}
