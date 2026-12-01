//! Lab 17-02 — Canary upstream selection
//!
//! **WHY:** After lane pick, map to concrete upstream cluster names.
//! **WORKED EXAMPLE:** Stable/canary → upstream id.
//! **HARD MODE:** Wipe; rebuild canary router.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    Stable,
    Canary,
}

pub struct CanaryRouter {
    pub stable: &'static str,
    pub canary: &'static str,
    pub canary_percent: u8,
}

impl CanaryRouter {
    pub fn pick(&self, roll_0_99: u8) -> &'static str {
        let r = roll_0_99 % 100;
        if r < self.canary_percent {
            self.canary
        } else {
            self.stable
        }
    }

    pub fn lane_for(&self, upstream: &str) -> Option<Lane> {
        if upstream == self.stable {
            Some(Lane::Stable)
        } else if upstream == self.canary {
            Some(Lane::Canary)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_to_clusters() {
        let r = CanaryRouter {
            stable: "api-v1",
            canary: "api-v2",
            canary_percent: 25,
        };
        assert_eq!(r.pick(0), "api-v2");
        assert_eq!(r.pick(25), "api-v1");
        assert_eq!(r.lane_for("api-v2"), Some(Lane::Canary));
    }
}
