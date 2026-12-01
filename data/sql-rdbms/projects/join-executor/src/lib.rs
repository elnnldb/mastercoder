//! Nested-loop and hash equijoin over toy relations.

pub type Row = Vec<i32>;

pub fn nested_loop_equijoin(left: &[Row], right: &[Row], lcol: usize, rcol: usize) -> Result<Vec<Row>, &'static str> {
    if left.iter().any(|r| r.len() <= lcol) || right.iter().any(|r| r.len() <= rcol) {
        return Err("col-oob");
    }
    let mut out = Vec::new();
    for l in left {
        for r in right {
            if l[lcol] == r[rcol] {
                let mut row = l.clone();
                row.extend(r.iter().copied());
                out.push(row);
            }
        }
    }
    Ok(out)
}

pub fn hash_equijoin(left: &[Row], right: &[Row], lcol: usize, rcol: usize) -> Result<Vec<Row>, &'static str> {
    use std::collections::HashMap;
    if left.iter().any(|r| r.len() <= lcol) || right.iter().any(|r| r.len() <= rcol) {
        return Err("col-oob");
    }
    let mut idx: HashMap<i32, Vec<&Row>> = HashMap::new();
    for r in right {
        idx.entry(r[rcol]).or_default().push(r);
    }
    let mut out = Vec::new();
    for l in left {
        if let Some(rs) = idx.get(&l[lcol]) {
            for r in rs {
                let mut row = l.clone();
                row.extend(r.iter().copied());
                out.push(row);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_match() {
        let left = vec![vec![1, 10], vec![2, 20]];
        let right = vec![vec![2, 99], vec![3, 88]];
        let a = nested_loop_equijoin(&left, &right, 0, 0).unwrap();
        let b = hash_equijoin(&left, &right, 0, 0).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0], vec![2, 20, 2, 99]);
    }

    #[test]
    fn empty_edges() {
        let left: Vec<Row> = vec![];
        let right = vec![vec![1]];
        assert!(nested_loop_equijoin(&left, &right, 0, 0).unwrap().is_empty());
        assert_eq!(hash_equijoin(&[vec![1]], &right, 1, 0), Err("col-oob"));
    }
}
