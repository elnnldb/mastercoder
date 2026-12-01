//! Lab 02-02 — ASN.1 → Java type table
//!
//! **WHY:** Same IR, different target surface (Long / byte[] / class).
//! **WORKED EXAMPLE:** OCTET STRING → byte[]; SEQUENCE → class name.
//! **HARD MODE:** Rebuild; contrast Optional vs rust Option later modules.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asn1Kind {
    Integer,
    Boolean,
    OctetString,
    Sequence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaMapping {
    pub java_ty: String,
    pub notes: &'static str,
}

pub fn map_to_java(kind: Asn1Kind, type_name: &str) -> JavaMapping {
    match kind {
        Asn1Kind::Integer => JavaMapping {
            java_ty: "long".into(),
            notes: "teaching default; BigInteger for unconstrained",
        },
        Asn1Kind::Boolean => JavaMapping {
            java_ty: "boolean".into(),
            notes: "direct",
        },
        Asn1Kind::OctetString => JavaMapping {
            java_ty: "byte[]".into(),
            notes: "owned array",
        },
        Asn1Kind::Sequence => JavaMapping {
            java_ty: type_name.to_string(),
            notes: "emit as class or record",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table() {
        assert_eq!(map_to_java(Asn1Kind::Integer, "X").java_ty, "long");
        assert_eq!(map_to_java(Asn1Kind::OctetString, "X").java_ty, "byte[]");
        assert_eq!(map_to_java(Asn1Kind::Sequence, "Person").java_ty, "Person");
        assert_eq!(map_to_java(Asn1Kind::Boolean, "X").java_ty, "boolean");
    }
}
