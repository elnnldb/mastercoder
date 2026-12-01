//! Lab 14-01 — Seq scan cost
//!
//! **WHY:** Planners estimate sequential scan cost from page count × seq_page_cost.
//! **WORKED EXAMPLE:** cost = n_pages * seq_page_cost + n_rows * cpu_tuple_cost.
//! **HARD MODE:** Wipe; rebuild seq_scan_cost.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CostParams {
    pub seq_page_cost: f64,
    pub cpu_tuple_cost: f64,
}

pub fn seq_scan_cost(n_pages: u64, n_rows: u64, p: CostParams) -> f64 {
    (n_pages as f64) * p.seq_page_cost + (n_rows as f64) * p.cpu_tuple_cost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_formula() {
        let p = CostParams {
            seq_page_cost: 1.0,
            cpu_tuple_cost: 0.01,
        };
        let c = seq_scan_cost(100, 1000, p);
        assert!((c - 110.0).abs() < 1e-9);
    }

    #[test]
    fn zero_rows() {
        let p = CostParams {
            seq_page_cost: 1.0,
            cpu_tuple_cost: 0.01,
        };
        assert_eq!(seq_scan_cost(10, 0, p), 10.0);
    }

    #[test]
    fn scales_with_pages() {
        let p = CostParams {
            seq_page_cost: 1.0,
            cpu_tuple_cost: 0.0,
        };
        assert!(seq_scan_cost(200, 0, p) > seq_scan_cost(100, 0, p));
    }
}
