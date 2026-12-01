//! Lab 07-02 — Schema validation error set
//!
//! **WHY:** APIs must return field-level errors, not a single bool.
//! **WORKED EXAMPLE:** Accumulate field violations with caps.
//! **HARD MODE:** Cap violation list; unknown fields fail closed when strict.
//!
//! Failure modes: unbounded-violations · strict-unknown · empty-field

use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub field: String,
    pub code: &'static str,
}

pub fn validate(
    fields: &[(&str, &str)],
    allowed: &BTreeSet<&str>,
    strict: bool,
    max_violations: usize,
) -> Result<(), Vec<Violation>> {
    let mut viol = Vec::new();
    let push = |viol: &mut Vec<Violation>, field: &str, code: &'static str| {
        if viol.len() < max_violations {
            viol.push(Violation {
                field: field.into(),
                code,
            });
        }
    };
    if max_violations == 0 {
        return Err(vec![Violation {
            field: "*".into(),
            code: "max-zero",
        }]);
    }
    for (k, v) in fields {
        if k.is_empty() {
            push(&mut viol, "*", "empty-field");
            continue;
        }
        if !allowed.contains(k) {
            if strict {
                push(&mut viol, k, "unknown-field");
            }
            continue;
        }
        if v.trim().is_empty() {
            push(&mut viol, k, "empty-value");
        }
    }
    if viol.is_empty() {
        Ok(())
    } else {
        Err(viol)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_when_valid() {
        let allowed = BTreeSet::from(["name", "age"]);
        assert!(validate(&[("name", "a"), ("age", "1")], &allowed, true, 8).is_ok());
    }

    #[test]
    fn strict_unknown_and_empty() {
        let allowed = BTreeSet::from(["name"]);
        let err = validate(&[("name", ""), ("x", "1")], &allowed, true, 8).unwrap_err();
        assert!(err.iter().any(|v| v.code == "empty-value"));
        assert!(err.iter().any(|v| v.code == "unknown-field"));
    }

    #[test]
    fn caps_violations() {
        let allowed = BTreeSet::from(["a"]);
        let fields = [("b", "1"), ("c", "1"), ("d", "1")];
        let err = validate(&fields, &allowed, true, 2).unwrap_err();
        assert_eq!(err.len(), 2);
    }
}
