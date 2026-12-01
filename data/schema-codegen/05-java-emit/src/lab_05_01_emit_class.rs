//! Lab 05-01 — Emit Java class stub from same IR shape
//!
//! **WHY:** Multi-target starts by sharing IR, swapping surface syntax.
//! **WORKED EXAMPLE:** Person fields → `public class Person { public long age; }`.
//! **HARD MODE:** Wipe; emit getters optional (keep fields public for teaching).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrType {
    Integer,
    OctetString,
    Boolean,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrField {
    pub name: String,
    pub ty: IrType,
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrStruct {
    pub name: String,
    pub fields: Vec<IrField>,
}

fn java_ty(ty: &IrType, optional: bool) -> String {
    let base = match ty {
        IrType::Integer => "long",
        IrType::OctetString => "byte[]",
        IrType::Boolean => "boolean",
    };
    if optional {
        match ty {
            IrType::Integer => "Long".into(),
            IrType::Boolean => "Boolean".into(),
            IrType::OctetString => "byte[]".into(), // null for absent
        }
    } else {
        base.into()
    }
}

pub fn emit_class(s: &IrStruct, package: &str) -> String {
    let mut out = format!("package {package};\n\npublic class {} {{\n", s.name);
    for f in &s.fields {
        out.push_str(&format!(
            "    public {};\n",
            format!("{} {}", java_ty(&f.ty, f.optional), f.name)
        ));
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_person_class() {
        let s = IrStruct {
            name: "Person".into(),
            fields: vec![
                IrField {
                    name: "age".into(),
                    ty: IrType::Integer,
                    optional: false,
                },
                IrField {
                    name: "nick".into(),
                    ty: IrType::OctetString,
                    optional: true,
                },
            ],
        };
        let code = emit_class(&s, "com.example.asn1");
        assert!(code.contains("package com.example.asn1;"));
        assert!(code.contains("public class Person"));
        assert!(code.contains("public long age;"));
        assert!(code.contains("public byte[] nick;"));
    }
}
