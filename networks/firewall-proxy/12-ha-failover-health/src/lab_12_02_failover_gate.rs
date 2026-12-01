//! Lab 12-02 — Active/standby failover gate
//!
//! **WHY:** Failover only when active unhealthy AND standby healthy.
//! **WORKED EXAMPLE:** Gate returns whether to promote standby.
//! **HARD MODE:** Wipe; rebuild `should_failover`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_12_01_health_check::HealthProbe;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaRole {
    Active,
    Standby,
}

#[derive(Debug, Clone)]
pub struct HaPair {
    pub active: HealthProbe,
    pub standby: HealthProbe,
}

pub fn should_failover(pair: &HaPair) -> bool {
    !pair.active.is_healthy() && pair.standby.is_healthy()
}

pub fn traffic_owner(pair: &HaPair) -> HaRole {
    if should_failover(pair) {
        HaRole::Standby
    } else {
        HaRole::Active
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(ok: bool) -> HealthProbe {
        HealthProbe {
            success: ok,
            rtt_ms: 10,
            max_rtt_ms: 50,
        }
    }

    #[test]
    fn failover_when_active_down() {
        let pair = HaPair {
            active: probe(false),
            standby: probe(true),
        };
        assert!(should_failover(&pair));
        assert_eq!(traffic_owner(&pair), HaRole::Standby);
    }

    #[test]
    fn stay_when_active_ok() {
        let pair = HaPair {
            active: probe(true),
            standby: probe(true),
        };
        assert!(!should_failover(&pair));
        assert_eq!(traffic_owner(&pair), HaRole::Active);
    }

    #[test]
    fn no_failover_if_standby_also_down() {
        let pair = HaPair {
            active: probe(false),
            standby: probe(false),
        };
        assert!(!should_failover(&pair));
    }
}
