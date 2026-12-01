//! Lab 13-02 — Optional dependency gate
//!
//! **WHY:** Optional deps must be gated by features so default builds stay lean.
//! **WORKED EXAMPLE:** DepGate checks Cargo-like feature/optional pairs.
//! **HARD MODE:** rebuild; require every optional dep to name a feature.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dep {
    pub name: String,
    pub optional: bool,
    pub feature_gate: Option<String>,
}

pub fn validate_optional_deps(deps: &[Dep]) -> Result<(), Vec<String>> {
    let mut errs = Vec::new();
    for d in deps {
        if d.optional && d.feature_gate.is_none() {
            errs.push(format!("{}: optional without feature", d.name));
        }
        if !d.optional && d.feature_gate.is_some() {
            errs.push(format!("{}: non-optional with feature gate", d.name));
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        Err(errs)
    }
}

pub fn enabled_deps(deps: &[Dep], features: &[&str]) -> Vec<String> {
    deps.iter()
        .filter(|d| {
            if !d.optional {
                true
            } else {
                d.feature_gate
                    .as_ref()
                    .map(|f| features.contains(&f.as_str()))
                    .unwrap_or(false)
            }
        })
        .map(|d| d.name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates() {
        let deps = vec![
            Dep {
                name: "serde".into(),
                optional: false,
                feature_gate: None,
            },
            Dep {
                name: "tokio".into(),
                optional: true,
                feature_gate: Some("async".into()),
            },
            Dep {
                name: "bad".into(),
                optional: true,
                feature_gate: None,
            },
        ];
        let err = validate_optional_deps(&deps).unwrap_err();
        assert!(err[0].contains("bad"));
        let ok_deps = &deps[..2];
        validate_optional_deps(ok_deps).unwrap();
        assert_eq!(
            enabled_deps(ok_deps, &["async"]),
            vec!["serde".to_string(), "tokio".to_string()]
        );
        assert_eq!(enabled_deps(ok_deps, &[]), vec!["serde".to_string()]);
    }
}
