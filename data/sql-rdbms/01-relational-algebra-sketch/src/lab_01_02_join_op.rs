//! Lab 01-02 — Join op
//!
//! **WHY:** Equijoin composes relations on matching keys — core of SQL JOIN.
//! **WORKED EXAMPLE:** Nested equijoin on toy left/right rows.
//! **HARD MODE:** Wipe; rebuild equijoin.

use std::collections::BTreeMap;

pub type Row = BTreeMap<&'static str, i64>;

pub fn equijoin(left: &[Row], right: &[Row], lkey: &str, rkey: &str) -> Vec<Row> {
    let mut out = Vec::new();
    for l in left {
        let Some(lv) = l.get(lkey).copied() else { continue };
        for r in right {
            if r.get(rkey).copied() == Some(lv) {
                let mut m = l.clone();
                for (k, v) in r {
                    m.entry(k).or_insert(*v);
                }
                out.push(m);
            }
        }
    }
    out
}

fn row(pairs: &[(&'static str, i64)]) -> Row {
    pairs.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_on_key() {
        let left = vec![row(&[("id", 1), ("n", 10)]), row(&[("id", 2), ("n", 20)])];
        let right = vec![row(&[("uid", 1), ("c", 5)]), row(&[("uid", 3), ("c", 7)])];
        let got = equijoin(&left, &right, "id", "uid");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0]["n"], 10);
        assert_eq!(got[0]["c"], 5);
    }

    #[test]
    fn no_match_empty() {
        let left = vec![row(&[("id", 9)])];
        let right = vec![row(&[("uid", 1)])];
        assert!(equijoin(&left, &right, "id", "uid").is_empty());
    }

    #[test]
    fn many_to_one() {
        let left = vec![row(&[("id", 1)]), row(&[("id", 1)])];
        let right = vec![row(&[("uid", 1), ("x", 42)])];
        assert_eq!(equijoin(&left, &right, "id", "uid").len(), 2);
    }
}
