//! Lab 13-02 — Compare two emitters' field sets
//!
//! **WHY:** Multi-target codegen must agree on field names (post-mangle).
//! **WORKED EXAMPLE:** rust {age,nick} vs java {age,nick} → Ok; mismatch → Err.
//! **HARD MODE:** Rebuild diff; report missing/extra.

use crate::lab_13_01_field_set_extract::{java_field_names, rust_field_names};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDiff {
    pub only_left: Vec<String>,
    pub only_right: Vec<String>,
}

pub fn diff_field_sets(left: &[String], right: &[String]) -> FieldDiff {
    let mut only_left = Vec::new();
    let mut only_right = Vec::new();
    for x in left {
        if !right.contains(x) {
            only_left.push(x.clone());
        }
    }
    for x in right {
        if !left.contains(x) {
            only_right.push(x.clone());
        }
    }
    FieldDiff { only_left, only_right }
}

pub fn oracle_rust_vs_java(rust_code: &str, java_code: &str) -> Result<(), FieldDiff> {
    let l = rust_field_names(rust_code);
    let r = java_field_names(java_code);
    let d = diff_field_sets(&l, &r);
    if d.only_left.is_empty() && d.only_right.is_empty() {
        Ok(())
    } else {
        Err(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agree() {
        let rust = "pub struct P {\n    pub age: i64,\n    pub nick: Option<Vec<u8>>,\n}\n";
        let java = "public class P {\n    public long age;\n    public byte[] nick;\n}\n";
        assert!(oracle_rust_vs_java(rust, java).is_ok());
    }

    #[test]
    fn disagree() {
        let rust = "pub struct P {\n    pub age: i64,\n}\n";
        let java = "public class P {\n    public long age;\n    public byte[] nick;\n}\n";
        let err = oracle_rust_vs_java(rust, java).unwrap_err();
        assert_eq!(err.only_right, vec!["nick"]);
    }
}
