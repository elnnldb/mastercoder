//! Lab 06-02 — Dispatch emitters by target name
//!
//! **WHY:** CLIs select backends by string; registry keeps trait objects pluggable.
//! **WORKED EXAMPLE:** "rust" → RustEmitter output; unknown → Err.
//! **HARD MODE:** Rebuild registry without looking.

use crate::lab_06_01_emitter_trait::{Emitter, IrStruct, JavaEmitter, RustEmitter};

pub fn emit_for_target(target: &str, s: &IrStruct) -> Result<String, String> {
    match target {
        "rust" => Ok(RustEmitter.emit(s)),
        "java" => Ok(JavaEmitter.emit(s)),
        other => Err(format!("unknown target: {other}")),
    }
}

pub fn supported_targets() -> Vec<&'static str> {
    vec!["rust", "java"]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_06_01_emitter_trait::IrField;

    #[test]
    fn dispatch() {
        let s = IrStruct {
            name: "A".into(),
            fields: vec![IrField {
                name: "x".into(),
                rust_hint: "i64".into(),
                java_hint: "long".into(),
            }],
        };
        assert!(emit_for_target("rust", &s).unwrap().contains("struct A"));
        assert!(emit_for_target("java", &s).unwrap().contains("class A"));
        assert!(emit_for_target("go", &s).is_err());
        assert_eq!(supported_targets(), vec!["rust", "java"]);
    }
}
