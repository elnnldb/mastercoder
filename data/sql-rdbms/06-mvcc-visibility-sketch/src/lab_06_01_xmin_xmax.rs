//! Lab 06-01 — xmin / xmax
//!
//! **WHY:** Postgres-style MVCC stamps row versions with creating/deleting xids.
//! **WORKED EXAMPLE:** Tuple header xmin/xmax helpers.
//! **HARD MODE:** Wipe; rebuild is_deleted / created_by.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Xid(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeapTuple {
    pub xmin: Xid,
    pub xmax: Option<Xid>,
    pub data: i64,
}

impl HeapTuple {
    pub fn created_by(&self) -> Xid {
        self.xmin
    }

    pub fn is_deleted(&self) -> bool {
        self.xmax.is_some()
    }

    pub fn deleted_by(&self) -> Option<Xid> {
        self.xmax
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_tuple() {
        let t = HeapTuple {
            xmin: Xid(10),
            xmax: None,
            data: 42,
        };
        assert_eq!(t.created_by(), Xid(10));
        assert!(!t.is_deleted());
        assert_eq!(t.deleted_by(), None);
    }

    #[test]
    fn deleted_tuple() {
        let t = HeapTuple {
            xmin: Xid(10),
            xmax: Some(Xid(20)),
            data: 42,
        };
        assert!(t.is_deleted());
        assert_eq!(t.deleted_by(), Some(Xid(20)));
    }

    #[test]
    fn data_preserved() {
        let t = HeapTuple {
            xmin: Xid(1),
            xmax: None,
            data: 7,
        };
        assert_eq!(t.data, 7);
    }
}
