//! Lab 03-02 — Hash join sketch
//!
//! **WHY:** Hash join builds a hash table on one side then probes — typical for equijoins.
//! **WORKED EXAMPLE:** Build on right, probe with left; same results as nested-loop.
//! **HARD MODE:** Wipe; rebuild hash_join.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tuple {
    pub key: i64,
    pub payload: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joined {
    pub key: i64,
    pub left: &'static str,
    pub right: &'static str,
}

pub fn hash_join(left: &[Tuple], right: &[Tuple]) -> Vec<Joined> {
    let mut build: HashMap<i64, Vec<&'static str>> = HashMap::new();
    for r in right {
        build.entry(r.key).or_default().push(r.payload);
    }
    let mut out = Vec::new();
    for l in left {
        if let Some(rs) = build.get(&l.key) {
            for rp in rs {
                out.push(Joined {
                    key: l.key,
                    left: l.payload,
                    right: rp,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_nested_semantics() {
        let l = vec![
            Tuple { key: 1, payload: "a" },
            Tuple { key: 2, payload: "b" },
        ];
        let r = vec![
            Tuple { key: 1, payload: "x" },
            Tuple { key: 2, payload: "y" },
        ];
        let got = hash_join(&l, &r);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].right, "x");
    }

    #[test]
    fn miss_key() {
        let l = vec![Tuple { key: 9, payload: "a" }];
        let r = vec![Tuple { key: 1, payload: "x" }];
        assert!(hash_join(&l, &r).is_empty());
    }

    #[test]
    fn build_side_multi() {
        let l = vec![Tuple { key: 1, payload: "a" }];
        let r = vec![
            Tuple { key: 1, payload: "x" },
            Tuple { key: 1, payload: "z" },
        ];
        assert_eq!(hash_join(&l, &r).len(), 2);
    }
}
