//! Lab 00-02 — Perimeter byte caps
//!
//! **WHY:** Uncapped parsers are the common path to worker OOM on the wire edge.
//! **WORKED EXAMPLE:** `admit_frame(len, max)` before decode.
//! **HARD MODE:** Wipe; rebuild caps table.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapVerdict {
    Admit,
    DenyOversize,
    DenyZero,
}

pub fn admit_frame(len: usize, max: usize) -> CapVerdict {
    if len == 0 {
        return CapVerdict::DenyZero;
    }
    if len > max {
        return CapVerdict::DenyOversize;
    }
    CapVerdict::Admit
}

pub fn layered_cap(len: usize, link_max: usize, app_max: usize) -> CapVerdict {
    let v = admit_frame(len, link_max);
    if v != CapVerdict::Admit {
        return v;
    }
    admit_frame(len, app_max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_in_range() {
        assert_eq!(admit_frame(512, 4096), CapVerdict::Admit);
    }

    #[test]
    fn rejects_oversize_and_zero() {
        assert_eq!(admit_frame(0, 100), CapVerdict::DenyZero);
        assert_eq!(admit_frame(101, 100), CapVerdict::DenyOversize);
    }

    #[test]
    fn stricter_app_cap() {
        assert_eq!(layered_cap(2000, 4096, 1024), CapVerdict::DenyOversize);
        assert_eq!(layered_cap(512, 4096, 1024), CapVerdict::Admit);
    }
}
