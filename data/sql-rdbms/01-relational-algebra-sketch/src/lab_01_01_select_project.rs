//! Lab 01-01 — Select & project
//!
//! **WHY:** Filter (select) and column subset (project) are the algebra under WHERE/SELECT.
//! **WORKED EXAMPLE:** Toy relation with select_where + project_cols.
//! **HARD MODE:** Wipe; rebuild select_where / project_cols.

use std::collections::BTreeMap;

pub type Row = BTreeMap<&'static str, i64>;

pub fn select_where(rows: &[Row], col: &str, eq: i64) -> Vec<Row> {
    rows.iter()
        .filter(|r| r.get(col).copied() == Some(eq))
        .cloned()
        .collect()
}

pub fn project_cols(rows: &[Row], cols: &[&'static str]) -> Vec<Row> {
    rows.iter()
        .map(|r| {
            let mut out = Row::new();
            for c in cols {
                if let Some(v) = r.get(c) {
                    out.insert(*c, *v);
                }
            }
            out
        })
        .collect()
}

fn row(pairs: &[(&'static str, i64)]) -> Row {
    pairs.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_filters() {
        let data = vec![
            row(&[("id", 1), ("age", 30)]),
            row(&[("id", 2), ("age", 40)]),
            row(&[("id", 3), ("age", 30)]),
        ];
        let got = select_where(&data, "age", 30);
        assert_eq!(got.len(), 2);
        assert_eq!(got[0]["id"], 1);
    }

    #[test]
    fn project_drops_cols() {
        let data = vec![row(&[("id", 1), ("age", 30), ("x", 9)])];
        let got = project_cols(&data, &["id", "age"]);
        assert_eq!(got[0].len(), 2);
        assert!(!got[0].contains_key("x"));
    }

    #[test]
    fn select_then_project() {
        let data = vec![
            row(&[("id", 1), ("dept", 10)]),
            row(&[("id", 2), ("dept", 20)]),
        ];
        let filtered = select_where(&data, "dept", 10);
        let proj = project_cols(&filtered, &["id"]);
        assert_eq!(proj, vec![row(&[("id", 1)])]);
    }
}
