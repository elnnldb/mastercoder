//! Lab 07-01 — Semver compatibility
//!
//! **WHY:** Breaking changes need major bumps. Detect additive vs breaking field sets.
//! **WORKED EXAMPLE:** add optional field = compatible; remove/rename = breaking.
//! **HARD MODE:** blank and rebuild.

use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct Schema {
    pub required: BTreeSet<&'static str>,
    pub optional: BTreeSet<&'static str>,
}

impl Schema {
    pub fn fields(&self) -> BTreeSet<&'static str> {
        self.required.union(&self.optional).copied().collect()
    }
}

pub fn is_backward_compatible(old: &Schema, new: &Schema) -> bool {
    let new_fields = new.fields();
    let old_fields = old.fields();
    if !old.required.is_subset(&new_fields) {
        return false;
    }
    if !old_fields.is_subset(&new_fields) {
        return false;
    }
    if !new.required.is_subset(&old_fields) {
        return false;
    }
    true
}

pub fn bump_kind(old: &Schema, new: &Schema) -> &'static str {
    if is_backward_compatible(old, new) {
        if !new.fields().difference(&old.fields()).collect::<BTreeSet<_>>().is_empty() {
            "minor"
        } else {
            "patch"
        }
    } else {
        "major"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_optional_minor() {
        let old = Schema { required: BTreeSet::from(["id"]), optional: BTreeSet::new() };
        let new = Schema { required: BTreeSet::from(["id"]), optional: BTreeSet::from(["nick"]) };
        assert!(is_backward_compatible(&old, &new));
        assert_eq!(bump_kind(&old, &new), "minor");
    }

    #[test]
    fn remove_field_major() {
        let old = Schema { required: BTreeSet::from(["id", "name"]), optional: BTreeSet::new() };
        let new = Schema { required: BTreeSet::from(["id"]), optional: BTreeSet::new() };
        assert!(!is_backward_compatible(&old, &new));
        assert_eq!(bump_kind(&old, &new), "major");
    }
}
