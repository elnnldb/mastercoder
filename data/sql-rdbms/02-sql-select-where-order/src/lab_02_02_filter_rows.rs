//! Lab 02-02 — Filter rows
//!
//! **WHY:** WHERE evaluates a predicate over scanned rows before projection.
//! **WORKED EXAMPLE:** Apply Pred to in-memory rows; optional ORDER BY.
//! **HARD MODE:** Wipe; rebuild filter_and_order.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pred {
    pub column: &'static str,
    pub op: Cmp,
    pub value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Eq,
    Gt,
    Lt,
}

pub type Row = Vec<(&'static str, i64)>;

fn get(row: &Row, col: &str) -> Option<i64> {
    row.iter().find(|(c, _)| *c == col).map(|(_, v)| *v)
}

pub fn matches(row: &Row, pred: &Pred) -> bool {
    let Some(v) = get(row, pred.column) else { return false };
    match pred.op {
        Cmp::Eq => v == pred.value,
        Cmp::Gt => v > pred.value,
        Cmp::Lt => v < pred.value,
    }
}

pub fn filter_and_order(rows: &[Row], pred: Option<&Pred>, order: Option<&str>) -> Vec<Row> {
    let mut out: Vec<Row> = rows
        .iter()
        .filter(|r| pred.map(|p| matches(r, p)).unwrap_or(true))
        .cloned()
        .collect();
    if let Some(col) = order {
        out.sort_by_key(|r| get(r, col).unwrap_or(i64::MAX));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_gt() {
        let rows = vec![vec![("id", 1)], vec![("id", 5)], vec![("id", 3)]];
        let pred = Pred { column: "id", op: Cmp::Gt, value: 2 };
        let got = filter_and_order(&rows, Some(&pred), None);
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn orders_ascending() {
        let rows = vec![vec![("id", 3)], vec![("id", 1)], vec![("id", 2)]];
        let got = filter_and_order(&rows, None, Some("id"));
        assert_eq!(got.iter().map(|r| r[0].1).collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn filter_then_order() {
        let rows = vec![vec![("n", 10)], vec![("n", 4)], vec![("n", 7)]];
        let pred = Pred { column: "n", op: Cmp::Lt, value: 8 };
        let got = filter_and_order(&rows, Some(&pred), Some("n"));
        assert_eq!(got.iter().map(|r| r[0].1).collect::<Vec<_>>(), vec![4, 7]);
    }
}
