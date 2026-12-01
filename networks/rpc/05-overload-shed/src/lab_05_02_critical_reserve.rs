//! Lab 05-02 — Critical method reserve
//!
//! **WHY:** Shedding health/auth equally with bulk work bricks the fleet.
//! **HARD MODE:** Wipe; rebuild admit_with_reserve.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { Admit, Shed }

pub fn admit_with_reserve(
    inflight: u32,
    max_inflight: u32,
    reserve: u32,
    critical: bool,
) -> Decision {
    if max_inflight == 0 {
        return Decision::Shed;
    }
    let bulk_cap = max_inflight.saturating_sub(reserve);
    if critical {
        if inflight >= max_inflight {
            Decision::Shed
        } else {
            Decision::Admit
        }
    } else if inflight >= bulk_cap {
        Decision::Shed
    } else {
        Decision::Admit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_sheds_before_critical() {
        // max=10, reserve=2 → bulk_cap=8
        assert_eq!(admit_with_reserve(8, 10, 2, false), Decision::Shed);
        assert_eq!(admit_with_reserve(8, 10, 2, true), Decision::Admit);
        assert_eq!(admit_with_reserve(10, 10, 2, true), Decision::Shed);
    }
}
