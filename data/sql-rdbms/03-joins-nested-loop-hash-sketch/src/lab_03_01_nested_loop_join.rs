//! Lab 03-01 — Nested-loop join
//!
//! **WHY:** Nested-loop is the simplest physical equijoin algorithm.
//! **WORKED EXAMPLE:** For each outer row, scan inner for key match.
//! **HARD MODE:** Wipe; rebuild nested_loop_join.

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

pub fn nested_loop_join(left: &[Tuple], right: &[Tuple]) -> Vec<Joined> {
    let mut out = Vec::new();
    for l in left {
        for r in right {
            if l.key == r.key {
                out.push(Joined {
                    key: l.key,
                    left: l.payload,
                    right: r.payload,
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
    fn joins_matches() {
        let l = vec![
            Tuple { key: 1, payload: "a" },
            Tuple { key: 2, payload: "b" },
        ];
        let r = vec![
            Tuple { key: 2, payload: "x" },
            Tuple { key: 3, payload: "y" },
        ];
        let got = nested_loop_join(&l, &r);
        assert_eq!(got, vec![Joined { key: 2, left: "b", right: "x" }]);
    }

    #[test]
    fn empty_inner() {
        let l = vec![Tuple { key: 1, payload: "a" }];
        assert!(nested_loop_join(&l, &[]).is_empty());
    }

    #[test]
    fn multi_match() {
        let l = vec![Tuple { key: 1, payload: "a" }];
        let r = vec![
            Tuple { key: 1, payload: "x" },
            Tuple { key: 1, payload: "y" },
        ];
        assert_eq!(nested_loop_join(&l, &r).len(), 2);
    }
}
