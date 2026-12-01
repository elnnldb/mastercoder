//! Lab 02-01 — Memory limit gate
//!
//! **WHY:** cgroup memory.max is a hard ceiling — overage must be gated.
//! **WORKED EXAMPLE:** Compare usage vs limit; classify allow / soft / kill.
//! **HARD MODE:** Wipe; rebuild memory gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryVerdict {
    Allow,
    SoftThrottle,
    Kill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryLimit {
    pub limit_bytes: u64,
    /// Soft threshold as percent of limit (e.g. 80).
    pub soft_percent: u8,
}

pub fn memory_gate(usage_bytes: u64, lim: MemoryLimit) -> Result<MemoryVerdict, &'static str> {
    if lim.limit_bytes == 0 {
        return Err("limit_bytes must be > 0");
    }
    if lim.soft_percent == 0 || lim.soft_percent > 100 {
        return Err("soft_percent must be 1..=100");
    }
    if usage_bytes > lim.limit_bytes {
        return Ok(MemoryVerdict::Kill);
    }
    let soft = lim.limit_bytes.saturating_mul(u64::from(lim.soft_percent)) / 100;
    if usage_bytes >= soft {
        return Ok(MemoryVerdict::SoftThrottle);
    }
    Ok(MemoryVerdict::Allow)
}

pub fn headroom(usage_bytes: u64, lim: MemoryLimit) -> Option<u64> {
    lim.limit_bytes.checked_sub(usage_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_under_soft() {
        let lim = MemoryLimit { limit_bytes: 1000, soft_percent: 80 };
        assert_eq!(memory_gate(100, lim).unwrap(), MemoryVerdict::Allow);
        assert_eq!(headroom(100, lim), Some(900));
    }

    #[test]
    fn soft_then_kill() {
        let lim = MemoryLimit { limit_bytes: 1000, soft_percent: 80 };
        assert_eq!(memory_gate(800, lim).unwrap(), MemoryVerdict::SoftThrottle);
        assert_eq!(memory_gate(1001, lim).unwrap(), MemoryVerdict::Kill);
    }

    #[test]
    fn rejects_zero_limit() {
        let lim = MemoryLimit { limit_bytes: 0, soft_percent: 80 };
        assert!(memory_gate(0, lim).is_err());
    }
}
