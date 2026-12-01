//! Lab 04-01 — Emit Rust struct from IR
//!
//! **WHY:** Text emit from IR is the core of a Rust backend.
//! **WORKED EXAMPLE:** Person { age: Integer } → `pub struct Person { pub age: i64, }`.
//! **HARD MODE:** Wipe; emit with Option for optional fields.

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

fn rust_ty(ty: &IrType) -> &'static str {
    match ty {
        IrType::Integer => "i64",
        IrType::OctetString => "Vec<u8>",
        IrType::Boolean => "bool",
    }
}

pub fn emit_struct(s: &IrStruct) -> String {
    let mut out = format!("pub struct {} {{\n", s.name);
    for f in &s.fields {
        let base = rust_ty(&f.ty);
        let ty = if f.optional {
            format!("Option<{base}>")
        } else {
            base.to_string()
        };
        out.push_str(&format!("    pub {}: {},\n", f.name, ty));
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emit_person() {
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
        let code = emit_struct(&s);
        assert!(code.contains("pub struct Person"));
        assert!(code.contains("pub age: i64,"));
        assert!(code.contains("pub nick: Option<Vec<u8>>,"));
    }
}
