//! Lab 12-02 — Oracle subset equality
//!
//! **WHY:** Property checks over a generated subset catch fidelity bugs.
//! **WORKED EXAMPLE:** Oracle for list of atoms encode/parse.
//! **HARD MODE:** Wipe; rebuild check_oracle.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atoms(pub Vec<String>);

pub fn encode(a: &Atoms) -> String {
    a.0.join("|")
}

pub fn parse(s: &str) -> Atoms {
    if s.is_empty() {
        return Atoms(vec![]);
    }
    Atoms(s.split('|').map(str::to_string).collect())
}

pub fn check_oracle(samples: &[Atoms]) -> Result<(), String> {
    for (i, a) in samples.iter().enumerate() {
        // subset: atoms themselves must not contain '|'
        if a.0.iter().any(|x| x.contains('|')) {
            return Err(format!("sample {i} outside subset"));
        }
        let e = encode(a);
        let p = parse(&e);
        if &p != a {
            return Err(format!("parse mismatch at {i}"));
        }
        if encode(&p) != e {
            return Err(format!("encode mismatch at {i}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oracle_passes_subset() {
        let samples = vec![
            Atoms(vec![]),
            Atoms(vec!["a".into()]),
            Atoms(vec!["a".into(), "b".into(), "c".into()]),
        ];
        assert!(check_oracle(&samples).is_ok());
    }

    #[test]
    fn rejects_outside_subset() {
        let bad = vec![Atoms(vec!["a|b".into()])];
        assert!(check_oracle(&bad).is_err());
    }
}
