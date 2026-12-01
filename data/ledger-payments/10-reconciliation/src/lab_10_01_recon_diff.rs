//! Lab 10-01 — internal vs external reconciliation
//!
//! **WHY:** Ledger entries must match PSP/bank feeds. Diff by id reports
//! unmatched internals, unmatched externals, and amount mismatches.
//! **WORKED EXAMPLE:** internal A=10,B=5 vs external A=10,C=7 → unmatched
//! internal B, unmatched external C.
//! **HARD MODE:** Wipe; rebuild `reconcile`.
//! NO PAN — opaque entry ids + minor amounts only.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub amount_minor: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconIssue {
    UnmatchedInternal(Entry),
    UnmatchedExternal(Entry),
    AmountMismatch {
        id: String,
        internal: i64,
        external: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconReport {
    pub matched: usize,
    pub issues: Vec<ReconIssue>,
}

impl ReconReport {
    pub fn is_clean(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Legacy façade: signed scalar diff.
pub fn diff(internal: i64, psp: i64) -> i64 {
    internal - psp
}

pub fn index(entries: &[Entry]) -> Result<BTreeMap<String, i64>, &'static str> {
    let mut m = BTreeMap::new();
    for e in entries {
        if e.id.trim().is_empty() {
            return Err("empty id");
        }
        if m.insert(e.id.clone(), e.amount_minor).is_some() {
            return Err("duplicate id");
        }
    }
    Ok(m)
}

pub fn reconcile(internal: &[Entry], external: &[Entry]) -> Result<ReconReport, &'static str> {
    let inn = index(internal)?;
    let ext = index(external)?;
    let mut issues = Vec::new();
    let mut matched = 0usize;

    for (id, &iamt) in &inn {
        match ext.get(id) {
            None => issues.push(ReconIssue::UnmatchedInternal(Entry {
                id: id.clone(),
                amount_minor: iamt,
            })),
            Some(&eamt) if eamt != iamt => issues.push(ReconIssue::AmountMismatch {
                id: id.clone(),
                internal: iamt,
                external: eamt,
            }),
            Some(_) => matched += 1,
        }
    }
    for (id, &eamt) in &ext {
        if !inn.contains_key(id) {
            issues.push(ReconIssue::UnmatchedExternal(Entry {
                id: id.clone(),
                amount_minor: eamt,
            }));
        }
    }
    Ok(ReconReport { matched, issues })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(id: &str, amt: i64) -> Entry {
        Entry {
            id: id.into(),
            amount_minor: amt,
        }
    }

    #[test]
    fn clean_match() {
        let r = reconcile(&[e("a", 10), e("b", 5)], &[e("b", 5), e("a", 10)]).unwrap();
        assert!(r.is_clean());
        assert_eq!(r.matched, 2);
        assert_eq!(diff(10, 7), 3);
    }

    #[test]
    fn unmatched_both_sides() {
        let r = reconcile(&[e("a", 10), e("b", 5)], &[e("a", 10), e("c", 7)]).unwrap();
        assert!(!r.is_clean());
        assert_eq!(r.matched, 1);
        assert!(r.issues.iter().any(|i| matches!(i, ReconIssue::UnmatchedInternal(_))));
        assert!(r.issues.iter().any(|i| matches!(i, ReconIssue::UnmatchedExternal(_))));
    }

    #[test]
    fn amount_mismatch_and_dup() {
        let r = reconcile(&[e("a", 10)], &[e("a", 9)]).unwrap();
        assert_eq!(
            r.issues,
            vec![ReconIssue::AmountMismatch {
                id: "a".into(),
                internal: 10,
                external: 9
            }]
        );
        assert!(index(&[e("x", 1), e("x", 2)]).is_err());
    }
}
