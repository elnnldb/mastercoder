//! Lab 02-02 — CPU limit gate
//!
//! **WHY:** CPU limits (millicores / quota) throttle when usage exceeds budget.
//! **WORKED EXAMPLE:** Compare millicores used vs limit over a window.
//! **HARD MODE:** Wipe; rebuild CPU gate.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuVerdict {
    Allow,
    Throttle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuLimit {
    /// Hard cap in millicores (1000 = 1 CPU).
    pub limit_millicores: u32,
}

pub fn cpu_gate(used_millicores: u32, lim: CpuLimit) -> Result<CpuVerdict, &'static str> {
    if lim.limit_millicores == 0 {
        return Err("limit_millicores must be > 0");
    }
    if used_millicores > lim.limit_millicores {
        Ok(CpuVerdict::Throttle)
    } else {
        Ok(CpuVerdict::Allow)
    }
}

/// Fraction of limit used, scaled 0..=100 (capped).
pub fn cpu_utilization_percent(used_millicores: u32, lim: CpuLimit) -> Result<u32, &'static str> {
    if lim.limit_millicores == 0 {
        return Err("limit_millicores must be > 0");
    }
    let pct = (u64::from(used_millicores) * 100) / u64::from(lim.limit_millicores);
    Ok(pct.min(10_000) as u32) // allow >100 for overage reporting
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allow_under_limit() {
        let lim = CpuLimit { limit_millicores: 500 };
        assert_eq!(cpu_gate(250, lim).unwrap(), CpuVerdict::Allow);
        assert_eq!(cpu_utilization_percent(250, lim).unwrap(), 50);
    }

    #[test]
    fn throttle_when_over() {
        let lim = CpuLimit { limit_millicores: 500 };
        assert_eq!(cpu_gate(501, lim).unwrap(), CpuVerdict::Throttle);
        assert!(cpu_utilization_percent(1000, lim).unwrap() > 100);
    }

    #[test]
    fn rejects_zero() {
        assert!(cpu_gate(0, CpuLimit { limit_millicores: 0 }).is_err());
    }
}
