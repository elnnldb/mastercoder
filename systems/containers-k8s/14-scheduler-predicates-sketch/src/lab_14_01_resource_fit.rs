//! Lab 14-01 — Resource fit
//!
//! **WHY:** Scheduler rejects nodes that cannot satisfy CPU/memory requests.
//! **WORKED EXAMPLE:** allocatable − allocated ≥ request.
//! **HARD MODE:** Wipe; rebuild fits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resources {
    pub cpu_milli: u64,
    pub mem_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeAlloc {
    pub allocatable: Resources,
    pub allocated: Resources,
}

pub fn remaining(n: &NodeAlloc) -> Resources {
    Resources {
        cpu_milli: n.allocatable.cpu_milli.saturating_sub(n.allocated.cpu_milli),
        mem_bytes: n.allocatable.mem_bytes.saturating_sub(n.allocated.mem_bytes),
    }
}

pub fn fits(n: &NodeAlloc, req: &Resources) -> bool {
    let rem = remaining(n);
    rem.cpu_milli >= req.cpu_milli && rem.mem_bytes >= req.mem_bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_when_enough_headroom() {
        let n = NodeAlloc {
            allocatable: Resources { cpu_milli: 1000, mem_bytes: 1024 },
            allocated: Resources { cpu_milli: 400, mem_bytes: 256 },
        };
        assert!(fits(&n, &Resources { cpu_milli: 500, mem_bytes: 512 }));
        assert!(!fits(&n, &Resources { cpu_milli: 700, mem_bytes: 512 }));
    }

    #[test]
    fn remaining_saturates() {
        let n = NodeAlloc {
            allocatable: Resources { cpu_milli: 100, mem_bytes: 100 },
            allocated: Resources { cpu_milli: 150, mem_bytes: 20 },
        };
        assert_eq!(remaining(&n).cpu_milli, 0);
    }
}
