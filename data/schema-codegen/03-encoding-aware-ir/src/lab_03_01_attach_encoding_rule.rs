//! Lab 03-01 — Attach BER/DER/COER/PER choice to IR nodes
//!
//! **WHY:** Encoding rules are not “bytes later” — they change emit (TLV vs packed).
//! Cross-link: ../data-formats/ASN1_ENCODING.md
//! **WORKED EXAMPLE:** Person IR + Der → EncodedIr { rule: Der }.
//! **HARD MODE:** Rebuild; list which rules are unique (DER/CER/COER).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodingRule {
    Ber,
    Der,
    Coer,
    Per,
    Oer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrNode {
    pub type_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedIr {
    pub node: IrNode,
    pub rule: EncodingRule,
}

pub fn attach(node: IrNode, rule: EncodingRule) -> EncodedIr {
    EncodedIr { node, rule }
}

pub fn is_unique(rule: EncodingRule) -> bool {
    matches!(rule, EncodingRule::Der | EncodingRule::Coer)
}

pub fn itu_doc(rule: EncodingRule) -> &'static str {
    match rule {
        EncodingRule::Ber | EncodingRule::Der => "X.690",
        EncodingRule::Per => "X.691",
        EncodingRule::Oer | EncodingRule::Coer => "X.696",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attach_der() {
        let e = attach(
            IrNode {
                type_name: "Person".into(),
            },
            EncodingRule::Der,
        );
        assert_eq!(e.rule, EncodingRule::Der);
        assert!(is_unique(e.rule));
        assert_eq!(itu_doc(e.rule), "X.690");
    }

    #[test]
    fn coer_unique_oer_not() {
        assert!(is_unique(EncodingRule::Coer));
        assert!(!is_unique(EncodingRule::Oer));
        assert!(!is_unique(EncodingRule::Ber));
        assert_eq!(itu_doc(EncodingRule::Per), "X.691");
    }
}
