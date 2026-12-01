//! Lab 17-01 — Encoding-rules catalog as data
//!
//! **WHY:** Engineers must name the ITU rule set, uniqueness, and domain—not “ASN.1 bytes.”
//! **WORKED EXAMPLE:** DER → X.690, unique, PKI/CMS.
//! **HARD MODE:** Rebuild catalog from memory; every rule has itu_doc + uniqueness + use.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingRule {
    Ber,
    Cer,
    Der,
    Per,
    Uper,
    Oer,
    Coer,
    Xer,
    Jer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Uniqueness {
    /// Multiple encodings of one value may exist
    NonUnique,
    /// Canonical / distinguished profile aiming at one encoding
    Unique,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleInfo {
    pub rule: EncodingRule,
    pub itu_doc: &'static str,
    pub uniqueness: Uniqueness,
    pub typical_use: &'static str,
}

pub const CATALOG: &[RuleInfo] = &[
    RuleInfo {
        rule: EncodingRule::Ber,
        itu_doc: "X.690",
        uniqueness: Uniqueness::NonUnique,
        typical_use: "legacy TLV / flexible encoders",
    },
    RuleInfo {
        rule: EncodingRule::Cer,
        itu_doc: "X.690",
        uniqueness: Uniqueness::Unique,
        typical_use: "canonical BER-shaped (streaming-friendly)",
    },
    RuleInfo {
        rule: EncodingRule::Der,
        itu_doc: "X.690",
        uniqueness: Uniqueness::Unique,
        typical_use: "X.509 / CMS / signatures (PKI)",
    },
    RuleInfo {
        rule: EncodingRule::Per,
        itu_doc: "X.691",
        uniqueness: Uniqueness::NonUnique, // ALIGNED PER still has packing choices vs UPER nuance; treat base PER as non-canonical unless constrained profile
        typical_use: "3GPP / telecom compact (ALIGNED)",
    },
    RuleInfo {
        rule: EncodingRule::Uper,
        itu_doc: "X.691",
        uniqueness: Uniqueness::NonUnique,
        typical_use: "3GPP / radio compact (UNALIGNED)",
    },
    RuleInfo {
        rule: EncodingRule::Oer,
        itu_doc: "X.696",
        uniqueness: Uniqueness::NonUnique,
        typical_use: "octet-aligned compact codecs",
    },
    RuleInfo {
        rule: EncodingRule::Coer,
        itu_doc: "X.696",
        uniqueness: Uniqueness::Unique,
        typical_use: "ITS / V2X / IEEE 1609 canonical octets",
    },
    RuleInfo {
        rule: EncodingRule::Xer,
        itu_doc: "X.693",
        uniqueness: Uniqueness::NonUnique,
        typical_use: "XML debug / document exchange",
    },
    RuleInfo {
        rule: EncodingRule::Jer,
        itu_doc: "X.697",
        uniqueness: Uniqueness::NonUnique,
        typical_use: "JSON debug / web-facing ASN.1",
    },
];

pub fn lookup(rule: EncodingRule) -> Option<&'static RuleInfo> {
    CATALOG.iter().find(|r| r.rule == rule)
}

pub fn unique_rules() -> Vec<EncodingRule> {
    CATALOG
        .iter()
        .filter(|r| r.uniqueness == Uniqueness::Unique)
        .map(|r| r.rule)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_nine_rules() {
        assert_eq!(CATALOG.len(), 9);
        for rule in [
            EncodingRule::Ber,
            EncodingRule::Cer,
            EncodingRule::Der,
            EncodingRule::Per,
            EncodingRule::Uper,
            EncodingRule::Oer,
            EncodingRule::Coer,
            EncodingRule::Xer,
            EncodingRule::Jer,
        ] {
            assert!(lookup(rule).is_some());
        }
    }

    #[test]
    fn der_is_x690_unique_pki() {
        let d = lookup(EncodingRule::Der).unwrap();
        assert_eq!(d.itu_doc, "X.690");
        assert_eq!(d.uniqueness, Uniqueness::Unique);
        assert!(d.typical_use.contains("PKI") || d.typical_use.contains("X.509"));
    }

    #[test]
    fn coer_is_x696_unique() {
        let c = lookup(EncodingRule::Coer).unwrap();
        assert_eq!(c.itu_doc, "X.696");
        assert_eq!(c.uniqueness, Uniqueness::Unique);
    }

    #[test]
    fn unique_set() {
        let u = unique_rules();
        assert!(u.contains(&EncodingRule::Der));
        assert!(u.contains(&EncodingRule::Cer));
        assert!(u.contains(&EncodingRule::Coer));
        assert!(!u.contains(&EncodingRule::Ber));
    }
}
