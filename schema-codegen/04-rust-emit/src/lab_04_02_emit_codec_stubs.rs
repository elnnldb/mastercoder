//! Lab 04-02 — Emit encode/decode stubs from IR
//!
//! **WHY:** Production asn1c/protoc emit codecs; labs emit stubs to show the hook points.
//! **WORKED EXAMPLE:** `fn encode_person(...) -> Vec<u8>` + decode stub.
//! **HARD MODE:** Rebuild stubs; never claim they are X.690-complete.

use crate::lab_04_01_emit_struct::IrStruct;

pub fn emit_codec_stubs(s: &IrStruct) -> String {
    let n = &s.name;
    let snake = to_snake(n);
    let mut out = String::new();
    out.push_str(&format!("impl {n} {{\n"));
    out.push_str("    pub fn encode(&self) -> Vec<u8> {\n");
    out.push_str("        // stub: attach EncodingRule-specific body in real toolchains\n");
    out.push_str("        Vec::new()\n");
    out.push_str("    }\n");
    out.push_str("    pub fn decode(_buf: &[u8]) -> Result<Self, String> {\n");
    out.push_str(&format!("        Err(\"decode stub for {snake}\".into())\n"));
    out.push_str("    }\n");
    out.push_str("}\n");
    out
}

fn to_snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_04_01_emit_struct::{IrField, IrStruct, IrType};

    #[test]
    fn stubs() {
        let s = IrStruct {
            name: "Person".into(),
            fields: vec![IrField {
                name: "age".into(),
                ty: IrType::Integer,
                optional: false,
            }],
        };
        let code = emit_codec_stubs(&s);
        assert!(code.contains("fn encode(&self)"));
        assert!(code.contains("fn decode(_buf: &[u8])"));
        assert!(code.contains("decode stub for person"));
    }
}
