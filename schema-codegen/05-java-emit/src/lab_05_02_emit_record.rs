//! Lab 05-02 — Emit Java record stub from IR
//!
//! **WHY:** Modern Java targets prefer records for immutable SEQUENCE values.
//! **WORKED EXAMPLE:** `public record Person(long age, byte[] nick) {}`.
//! **HARD MODE:** Rebuild; boxed types for OPTIONAL primitives.

use crate::lab_05_01_emit_class::{IrField, IrStruct, IrType};

fn record_ty(ty: &IrType, optional: bool) -> String {
    if optional {
        match ty {
            IrType::Integer => "Long".into(),
            IrType::Boolean => "Boolean".into(),
            IrType::OctetString => "byte[]".into(),
        }
    } else {
        match ty {
            IrType::Integer => "long".into(),
            IrType::Boolean => "boolean".into(),
            IrType::OctetString => "byte[]".into(),
        }
    }
}

pub fn emit_record(s: &IrStruct, package: &str) -> String {
    let comps: Vec<String> = s
        .fields
        .iter()
        .map(|f| format!("{} {}", record_ty(&f.ty, f.optional), f.name))
        .collect();
    format!(
        "package {package};\n\npublic record {}({}) {{}}\n",
        s.name,
        comps.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_person_record() {
        let s = IrStruct {
            name: "Person".into(),
            fields: vec![
                IrField {
                    name: "age".into(),
                    ty: IrType::Integer,
                    optional: false,
                },
                IrField {
                    name: "flag".into(),
                    ty: IrType::Boolean,
                    optional: true,
                },
            ],
        };
        let code = emit_record(&s, "com.example.asn1");
        assert!(code.contains("public record Person(long age, Boolean flag) {}"));
    }
}
