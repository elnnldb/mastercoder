//! Lab 03-02 — Env vars
//!
//! **WHY:** Env keys must be unique and well-formed before runtime injection.
//! **WORKED EXAMPLE:** Merge/validate env list; last-write or reject duplicates.
//! **HARD MODE:** Wipe; rebuild env merge.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvVar {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvError {
    EmptyName,
    InvalidName,
    DuplicateName,
}

fn valid_name(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap();
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn validate_env(vars: &[EnvVar]) -> Result<(), EnvError> {
    let mut seen = Vec::new();
    for v in vars {
        if v.name.is_empty() {
            return Err(EnvError::EmptyName);
        }
        if !valid_name(&v.name) {
            return Err(EnvError::InvalidName);
        }
        if seen.contains(&v.name) {
            return Err(EnvError::DuplicateName);
        }
        seen.push(v.name.clone());
    }
    Ok(())
}

pub fn env_to_map(vars: &[EnvVar]) -> Result<BTreeMap<String, String>, EnvError> {
    validate_env(vars)?;
    Ok(vars.iter().map(|v| (v.name.clone(), v.value.clone())).collect())
}

/// Overlay `extra` onto `base` (extra wins); fail if either side invalid.
pub fn merge_env(base: &[EnvVar], extra: &[EnvVar]) -> Result<BTreeMap<String, String>, EnvError> {
    let mut m = env_to_map(base)?;
    for v in extra {
        if v.name.is_empty() {
            return Err(EnvError::EmptyName);
        }
        if !valid_name(&v.name) {
            return Err(EnvError::InvalidName);
        }
        m.insert(v.name.clone(), v.value.clone());
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(n: &str, v: &str) -> EnvVar {
        EnvVar { name: n.into(), value: v.into() }
    }

    #[test]
    fn validates_and_maps() {
        let vars = vec![e("PATH", "/bin"), e("PORT", "8080")];
        let m = env_to_map(&vars).unwrap();
        assert_eq!(m.get("PORT").unwrap(), "8080");
    }

    #[test]
    fn rejects_dup_and_bad_names() {
        assert_eq!(
            validate_env(&[e("A", "1"), e("A", "2")]),
            Err(EnvError::DuplicateName)
        );
        assert_eq!(validate_env(&[e("1BAD", "x")]), Err(EnvError::InvalidName));
    }

    #[test]
    fn merge_overlay_wins() {
        let base = vec![e("A", "1"), e("B", "2")];
        let extra = vec![e("B", "9")];
        let m = merge_env(&base, &extra).unwrap();
        assert_eq!(m.get("B").unwrap(), "9");
        assert_eq!(m.get("A").unwrap(), "1");
    }
}
