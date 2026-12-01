//! Lab 05-01 — Overload admission
//!
//! **WHY:** Unbounded queues turn latency into outages.
//! **WORKED EXAMPLE:** Admit under capacity; shed at max or when max is zero.
//! **HARD MODE:** Wipe; rebuild admit + headroom helpers.
//! Host façade — concurrency limiter without a live mesh.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { Admit, Shed }

pub fn admit(inflight: u32, max_inflight: u32) -> Decision {
    if max_inflight == 0 || inflight >= max_inflight {
        Decision::Shed
    } else {
        Decision::Admit
    }
}

pub fn headroom(inflight: u32, max_inflight: u32) -> u32 {
    max_inflight.saturating_sub(inflight)
}

pub fn utilization_pct(inflight: u32, max_inflight: u32) -> u32 {
    if max_inflight == 0 {
        return 100;
    }
    ((inflight as u64 * 100) / max_inflight as u64).min(100) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_under_cap() {
        assert_eq!(admit(3, 10), Decision::Admit);
        assert_eq!(headroom(3, 10), 7);
        assert_eq!(utilization_pct(3, 10), 30);
    }

    #[test]
    fn sheds_at_cap_and_zero_max() {
        assert_eq!(admit(10, 10), Decision::Shed);
        assert_eq!(admit(0, 0), Decision::Shed);
        assert_eq!(headroom(10, 10), 0);
        assert_eq!(utilization_pct(0, 0), 100);
    }
}
