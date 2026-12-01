//! Lab 14-02 — Index vs seq
//!
//! **WHY:** Choose the cheaper path: index lookup+heap vs sequential scan.
//! **WORKED EXAMPLE:** Compare sketch costs; pick Min.
//! **HARD MODE:** Wipe; rebuild choose_path.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path {
    SeqScan,
    IndexScan,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CostParams {
    pub seq_page_cost: f64,
    pub random_page_cost: f64,
    pub cpu_tuple_cost: f64,
}

pub fn seq_cost(n_pages: u64, n_rows: u64, p: CostParams) -> f64 {
    n_pages as f64 * p.seq_page_cost + n_rows as f64 * p.cpu_tuple_cost
}

/// Toy index: log2(n_rows) random probes + selectivity * n_rows heap fetches.
pub fn index_cost(n_rows: u64, selectivity: f64, p: CostParams) -> f64 {
    let depth = (n_rows.max(1) as f64).log2().max(1.0);
    let heap = selectivity * n_rows as f64;
    depth * p.random_page_cost + heap * p.random_page_cost + heap * p.cpu_tuple_cost
}

pub fn choose_path(
    n_pages: u64,
    n_rows: u64,
    selectivity: f64,
    p: CostParams,
) -> Path {
    let s = seq_cost(n_pages, n_rows, p);
    let i = index_cost(n_rows, selectivity, p);
    if i < s {
        Path::IndexScan
    } else {
        Path::SeqScan
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> CostParams {
        CostParams {
            seq_page_cost: 1.0,
            random_page_cost: 4.0,
            cpu_tuple_cost: 0.01,
        }
    }

    #[test]
    fn selective_prefers_index() {
        let path = choose_path(1000, 100_000, 0.0001, params());
        assert_eq!(path, Path::IndexScan);
    }

    #[test]
    fn unselective_prefers_seq() {
        let path = choose_path(10, 1000, 0.9, params());
        assert_eq!(path, Path::SeqScan);
    }

    #[test]
    fn costs_positive() {
        assert!(seq_cost(1, 1, params()) > 0.0);
        assert!(index_cost(100, 0.1, params()) > 0.0);
    }
}
