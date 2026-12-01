//! Lab 03-02 — Encoding rule changes emit strategy notes
//!
//! **WHY:** Same IR field set; DER emits TLV tags, PER packs bits, OER uses presence bitmap.
//! **WORKED EXAMPLE:** Der → "tlv"; Per → "packed-bits"; Oer → "octet+bitmap".
//! **HARD MODE:** Rebuild strategy map from ASN1_ENCODING.md memory.

use crate::lab_03_01_attach_encoding_rule::EncodingRule;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmitStrategy {
    pub wire_model: &'static str,
    pub needs_presence_bitmap: bool,
    pub tag_visible: bool,
}

pub fn strategy(rule: EncodingRule) -> EmitStrategy {
    match rule {
        EncodingRule::Ber | EncodingRule::Der => EmitStrategy {
            wire_model: "tlv",
            needs_presence_bitmap: false,
            tag_visible: true,
        },
        EncodingRule::Per => EmitStrategy {
            wire_model: "packed-bits",
            needs_presence_bitmap: true, // OPTIONAL bit-map in preamble
            tag_visible: false,
        },
        EncodingRule::Oer | EncodingRule::Coer => EmitStrategy {
            wire_model: "octet+bitmap",
            needs_presence_bitmap: true,
            tag_visible: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn der_tlv() {
        let s = strategy(EncodingRule::Der);
        assert_eq!(s.wire_model, "tlv");
        assert!(s.tag_visible);
        assert!(!s.needs_presence_bitmap);
    }

    #[test]
    fn per_and_oer_bitmap() {
        assert!(strategy(EncodingRule::Per).needs_presence_bitmap);
        assert!(strategy(EncodingRule::Oer).needs_presence_bitmap);
        assert!(!strategy(EncodingRule::Per).tag_visible);
    }
}
