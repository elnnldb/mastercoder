//! Lab 06-02 — Snapshot visible
//!
//! **WHY:** A snapshot decides which xmin/xmax versions a query may see.
//! **WORKED EXAMPLE:** Simplified visibility: xmin < snap_xmax and (xmax is None or xmax >= snap_xmax).
//! **HARD MODE:** Wipe; rebuild is_visible.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Xid(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Snapshot {
    /// Exclusive upper bound: xids >= xmax are not yet visible as committed creators.
    pub xmax: Xid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeapTuple {
    pub xmin: Xid,
    pub xmax: Option<Xid>,
}

/// Toy rule: visible if created by xid < snap.xmax and not deleted by xid < snap.xmax.
pub fn is_visible(t: &HeapTuple, snap: Snapshot) -> bool {
    if t.xmin.0 >= snap.xmax.0 {
        return false;
    }
    match t.xmax {
        None => true,
        Some(dx) => dx.0 >= snap.xmax.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_committed_live() {
        let t = HeapTuple {
            xmin: Xid(5),
            xmax: None,
        };
        assert!(is_visible(&t, Snapshot { xmax: Xid(10) }));
    }

    #[test]
    fn hides_future_insert() {
        let t = HeapTuple {
            xmin: Xid(15),
            xmax: None,
        };
        assert!(!is_visible(&t, Snapshot { xmax: Xid(10) }));
    }

    #[test]
    fn hides_deleted_before_snap() {
        let t = HeapTuple {
            xmin: Xid(2),
            xmax: Some(Xid(8)),
        };
        assert!(!is_visible(&t, Snapshot { xmax: Xid(10) }));
    }

    #[test]
    fn sees_if_delete_not_yet_in_snap() {
        let t = HeapTuple {
            xmin: Xid(2),
            xmax: Some(Xid(12)),
        };
        assert!(is_visible(&t, Snapshot { xmax: Xid(10) }));
    }
}
