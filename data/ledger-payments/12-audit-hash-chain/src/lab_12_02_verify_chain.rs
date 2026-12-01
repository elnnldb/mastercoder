//! Lab 12-02 — verify audit hash chain / break detection
//!
//! **WHY:** Auditors recompute digests from the genesis seed through each
//! entry. Any rewrite, reorder, or drop fails verification.
//! **WORKED EXAMPLE:** entries [a,b,c] verify Ok; mutating b → BreakAt(1).
//! **HARD MODE:** Wipe; rebuild `verify_entries`.
//! TOY HASH only — NOT production crypto.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyErr {
    EmptyChain,
    EmptyEntry { index: usize },
    BreakAt { index: usize, expected: String, got: String },
    TipMismatch { expected: String, got: String },
}

/// Same toy FNV-1a as lab_12_01 (duplicated to keep labs independent).
fn toy_fnv1a(data: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn step(prev: &str, entry: &str) -> String {
    toy_fnv1a(&format!("{prev}||{entry}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainRecord {
    pub entry: String,
    pub digest: String,
}

pub fn build_records(genesis_seed: &str, entries: &[&str]) -> Result<Vec<ChainRecord>, VerifyErr> {
    if entries.is_empty() {
        return Err(VerifyErr::EmptyChain);
    }
    let mut prev = toy_fnv1a(genesis_seed);
    let mut out = Vec::with_capacity(entries.len());
    for (i, e) in entries.iter().enumerate() {
        if e.trim().is_empty() {
            return Err(VerifyErr::EmptyEntry { index: i });
        }
        let digest = step(&prev, e);
        out.push(ChainRecord {
            entry: (*e).to_string(),
            digest: digest.clone(),
        });
        prev = digest;
    }
    Ok(out)
}

pub fn verify_records(genesis_seed: &str, records: &[ChainRecord]) -> Result<(), VerifyErr> {
    if records.is_empty() {
        return Err(VerifyErr::EmptyChain);
    }
    let mut prev = toy_fnv1a(genesis_seed);
    for (i, r) in records.iter().enumerate() {
        if r.entry.trim().is_empty() {
            return Err(VerifyErr::EmptyEntry { index: i });
        }
        let expect = step(&prev, &r.entry);
        if expect != r.digest {
            return Err(VerifyErr::BreakAt {
                index: i,
                expected: expect,
                got: r.digest.clone(),
            });
        }
        prev = r.digest.clone();
    }
    Ok(())
}

pub fn verify_tip(genesis_seed: &str, entries: &[&str], expected_tip: &str) -> Result<(), VerifyErr> {
    let recs = build_records(genesis_seed, entries)?;
    let tip = &recs.last().unwrap().digest;
    if tip != expected_tip {
        return Err(VerifyErr::TipMismatch {
            expected: expected_tip.into(),
            got: tip.clone(),
        });
    }
    Ok(())
}

/// Legacy façade.
pub fn verify(prev: &str, payload: &str, expected: &str) -> bool {
    format!("{prev}|{payload}") == expected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_verifies() {
        let recs = build_records("g", &["a", "b", "c"]).unwrap();
        verify_records("g", &recs).unwrap();
        verify_tip("g", &["a", "b", "c"], &recs[2].digest).unwrap();
        assert!(verify("a", "b", "a|b"));
        assert!(!verify("a", "b", "x"));
    }

    #[test]
    fn detects_break() {
        let mut recs = build_records("g", &["a", "b", "c"]).unwrap();
        recs[1].entry = "MUTATED".into();
        assert!(matches!(
            verify_records("g", &recs),
            Err(VerifyErr::BreakAt { index: 1, .. })
        ));
    }

    #[test]
    fn tip_mismatch_and_empty() {
        let recs = build_records("g", &["a"]).unwrap();
        assert_eq!(
            verify_tip("g", &["a"], "deadbeef"),
            Err(VerifyErr::TipMismatch {
                expected: "deadbeef".into(),
                got: recs[0].digest.clone()
            })
        );
        assert_eq!(build_records("g", &[]), Err(VerifyErr::EmptyChain));
        assert_eq!(
            build_records("g", &["ok", ""]),
            Err(VerifyErr::EmptyEntry { index: 1 })
        );
    }
}
