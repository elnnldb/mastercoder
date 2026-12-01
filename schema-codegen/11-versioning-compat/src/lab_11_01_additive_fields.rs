//! Lab 11-01 — Additive fields / forward compatibility
//!
//! **WHY:** New OPTIONAL fields must not break old decoders that skip unknowns / ignore trailing.
//! **WORKED EXAMPLE:** v1 fields ⊂ v2 fields; compat if only OPTIONAL additions at end.
//! **HARD MODE:** Rebuild is_additive_compatible.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    pub optional: bool,
}

pub fn is_additive_compatible(old: &[Field], new: &[Field]) -> bool {
    if new.len() < old.len() {
        return false;
    }
    for (o, n) in old.iter().zip(new.iter()) {
        if o.name != n.name || o.optional != n.optional {
            return false;
        }
    }
    // any new fields must be OPTIONAL
    new[old.len()..].iter().all(|f| f.optional)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn additive_ok() {
        let v1 = vec![Field { name: "id".into(), optional: false }];
        let v2 = vec![
            Field { name: "id".into(), optional: false },
            Field { name: "nick".into(), optional: true },
        ];
        assert!(is_additive_compatible(&v1, &v2));
    }

    #[test]
    fn required_addition_breaks() {
        let v1 = vec![Field { name: "id".into(), optional: false }];
        let v2 = vec![
            Field { name: "id".into(), optional: false },
            Field { name: "need".into(), optional: false },
        ];
        assert!(!is_additive_compatible(&v1, &v2));
    }
}
