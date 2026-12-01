//! Lab 02-01 — ASN.1 primitive / constructed → Rust type table
//!
//! **WHY:** Codegen needs a deterministic mapping table before emit.
//! **WORKED EXAMPLE:** INTEGER → i64; OCTET STRING → Vec<u8>; SEQUENCE → struct name.
//! **HARD MODE:** Rebuild table; justify i64 vs BigInt tradeoff for teaching labs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asn1Kind {
    Integer,
    Boolean,
    OctetString,
    Sequence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustMapping {
    pub rust_ty: String,
    pub notes: &'static str,
}

pub fn map_to_rust(kind: Asn1Kind, type_name: &str) -> RustMapping {
    match kind {
        Asn1Kind::Integer => RustMapping {
            rust_ty: "i64".into(),
            notes: "teaching default; production may use BigInt / constrained width",
        },
        Asn1Kind::Boolean => RustMapping {
            rust_ty: "bool".into(),
            notes: "direct",
        },
        Asn1Kind::OctetString => RustMapping {
            rust_ty: "Vec<u8>".into(),
            notes: "owned bytes; zero-copy would use &[u8] with lifetimes",
        },
        Asn1Kind::Sequence => RustMapping {
            rust_ty: type_name.to_string(),
            notes: "emit as Rust struct with same type name (post-mangle)",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table() {
        assert_eq!(map_to_rust(Asn1Kind::Integer, "X").rust_ty, "i64");
        assert_eq!(map_to_rust(Asn1Kind::Boolean, "X").rust_ty, "bool");
        assert_eq!(map_to_rust(Asn1Kind::OctetString, "X").rust_ty, "Vec<u8>");
        assert_eq!(map_to_rust(Asn1Kind::Sequence, "Person").rust_ty, "Person");
    }
}
