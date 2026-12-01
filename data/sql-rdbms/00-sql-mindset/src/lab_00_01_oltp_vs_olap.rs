//! Lab 00-01 — OLTP vs OLAP
//!
//! **WHY:** Workload class drives schema, indexes, and hardware expectations.
//! **WORKED EXAMPLE:** Classify request patterns as OLTP or OLAP.
//! **HARD MODE:** Wipe; rebuild classify_workload.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkloadClass {
    Oltp,
    Olap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    PointLookupByPk,
    ShortReadWriteTxn,
    FullTableScanAgg,
    StarJoinWarehouse,
    HighQpsCheckout,
}

pub fn classify_workload(p: Pattern) -> WorkloadClass {
    match p {
        Pattern::PointLookupByPk | Pattern::ShortReadWriteTxn | Pattern::HighQpsCheckout => {
            WorkloadClass::Oltp
        }
        Pattern::FullTableScanAgg | Pattern::StarJoinWarehouse => WorkloadClass::Olap,
    }
}

pub fn prefers_row_store(p: Pattern) -> bool {
    classify_workload(p) == WorkloadClass::Oltp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkout_is_oltp() {
        assert_eq!(classify_workload(Pattern::HighQpsCheckout), WorkloadClass::Oltp);
        assert!(prefers_row_store(Pattern::PointLookupByPk));
    }

    #[test]
    fn warehouse_agg_is_olap() {
        assert_eq!(classify_workload(Pattern::FullTableScanAgg), WorkloadClass::Olap);
        assert_eq!(classify_workload(Pattern::StarJoinWarehouse), WorkloadClass::Olap);
        assert!(!prefers_row_store(Pattern::StarJoinWarehouse));
    }

    #[test]
    fn short_txn_is_oltp() {
        assert_eq!(classify_workload(Pattern::ShortReadWriteTxn), WorkloadClass::Oltp);
    }
}
