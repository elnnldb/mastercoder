//! Lab 03-02 — Weighted upstream selection
//!
//! **WHY:** Prefer stronger instances without sticky affinity.
//! **WORKED EXAMPLE:** Weighted pick via cumulative weights + index.
//! **HARD MODE:** Wipe; rebuild weighted selector.

#[derive(Debug, Clone, Copy)]
pub struct WeightedEp {
    pub name: &'static str,
    pub weight: u32,
}

/// Pick endpoint for `index` in a repeating weighted schedule (deterministic).
pub fn weighted_pick(eps: &[WeightedEp], index: u64) -> Option<&'static str> {
    let total: u64 = eps.iter().map(|e| e.weight as u64).sum();
    if total == 0 {
        return None;
    }
    let mut slot = index % total;
    for e in eps {
        if slot < e.weight as u64 {
            return Some(e.name);
        }
        slot -= e.weight as u64;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavier_gets_more_slots() {
        let eps = [
            WeightedEp { name: "a", weight: 1 },
            WeightedEp { name: "b", weight: 3 },
        ];
        let mut counts = [0u32; 2];
        for i in 0..400 {
            match weighted_pick(&eps, i).unwrap() {
                "a" => counts[0] += 1,
                "b" => counts[1] += 1,
                _ => panic!(),
            }
        }
        assert_eq!(counts[0], 100);
        assert_eq!(counts[1], 300);
    }

    #[test]
    fn zero_total_is_none() {
        let eps = [WeightedEp { name: "a", weight: 0 }];
        assert!(weighted_pick(&eps, 0).is_none());
    }
}
