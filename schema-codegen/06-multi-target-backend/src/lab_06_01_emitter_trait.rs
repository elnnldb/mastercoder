//! Lab 06-01 — Pluggable Emitter trait
//!
//! **WHY:** Multi-target backends share IR; Emitter trait isolates language surface.
//! **WORKED EXAMPLE:** RustEmitter vs JavaEmitter both implement Emitter::emit.
//! **HARD MODE:** Wipe; design trait with target_id + emit(IrStruct) -> String.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrField {
    pub name: String,
    pub rust_hint: String,
    pub java_hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrStruct {
    pub name: String,
    pub fields: Vec<IrField>,
}

pub trait Emitter {
    fn target_id(&self) -> &'static str;
    fn emit(&self, s: &IrStruct) -> String;
}

pub struct RustEmitter;
impl Emitter for RustEmitter {
    fn target_id(&self) -> &'static str {
        "rust"
    }
    fn emit(&self, s: &IrStruct) -> String {
        let mut out = format!("pub struct {} {{ ", s.name);
        for f in &s.fields {
            out.push_str(&format!("pub {}: {}, ", f.name, f.rust_hint));
        }
        out.push('}');
        out
    }
}

pub struct JavaEmitter;
impl Emitter for JavaEmitter {
    fn target_id(&self) -> &'static str {
        "java"
    }
    fn emit(&self, s: &IrStruct) -> String {
        let mut out = format!("class {} {{ ", s.name);
        for f in &s.fields {
            out.push_str(&format!("{} {}; ", f.java_hint, f.name));
        }
        out.push('}');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> IrStruct {
        IrStruct {
            name: "Msg".into(),
            fields: vec![IrField {
                name: "id".into(),
                rust_hint: "i64".into(),
                java_hint: "long".into(),
            }],
        }
    }

    #[test]
    fn rust_and_java() {
        let s = sample();
        let r = RustEmitter.emit(&s);
        let j = JavaEmitter.emit(&s);
        assert_eq!(RustEmitter.target_id(), "rust");
        assert_eq!(JavaEmitter.target_id(), "java");
        assert!(r.contains("pub id: i64"));
        assert!(j.contains("long id;"));
    }
}
