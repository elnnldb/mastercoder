//! Lab 12-01 — Health-check probe result
//!
//! **WHY:** HA pairs need probe success before traffic stays active.
//! **WORKED EXAMPLE:** Evaluate probe latency + success flag.
//! **HARD MODE:** Wipe; rebuild `HealthProbe::is_healthy`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone)]
pub struct HealthProbe {
    pub success: bool,
    pub rtt_ms: u32,
    pub max_rtt_ms: u32,
}

impl HealthProbe {
    pub fn is_healthy(&self) -> bool {
        self.success && self.rtt_ms <= self.max_rtt_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn healthy_probe() {
        let p = HealthProbe {
            success: true,
            rtt_ms: 5,
            max_rtt_ms: 50,
        };
        assert!(p.is_healthy());
    }

    #[test]
    fn slow_or_failed() {
        assert!(!HealthProbe {
            success: true,
            rtt_ms: 80,
            max_rtt_ms: 50,
        }
        .is_healthy());
        assert!(!HealthProbe {
            success: false,
            rtt_ms: 1,
            max_rtt_ms: 50,
        }
        .is_healthy());
    }
}
