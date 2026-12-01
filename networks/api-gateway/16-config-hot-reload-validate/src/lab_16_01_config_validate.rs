//! Lab 16-01 — Validate gateway config IR
//!
//! **WHY:** Bad config must not go live (empty routes, zero weights, etc.).
//! **WORKED EXAMPLE:** Validate ConfigIr invariants.
//! **HARD MODE:** Wipe; rebuild validator.

#[derive(Debug, Clone)]
pub struct RouteIr {
    pub path: String,
    pub cluster: String,
}

#[derive(Debug, Clone)]
pub struct ClusterIr {
    pub name: String,
    pub weight_sum: u32,
}

#[derive(Debug, Clone)]
pub struct ConfigIr {
    pub routes: Vec<RouteIr>,
    pub clusters: Vec<ClusterIr>,
}

pub fn validate(cfg: &ConfigIr) -> Result<(), &'static str> {
    if cfg.routes.is_empty() {
        return Err("no routes");
    }
    if cfg.clusters.is_empty() {
        return Err("no clusters");
    }
    for r in &cfg.routes {
        if r.path.is_empty() || !r.path.starts_with('/') {
            return Err("bad route path");
        }
        if !cfg.clusters.iter().any(|c| c.name == r.cluster) {
            return Err("route cluster missing");
        }
    }
    for c in &cfg.clusters {
        if c.name.is_empty() || c.weight_sum == 0 {
            return Err("bad cluster");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ok_and_bad() {
        let ok = ConfigIr {
            routes: vec![RouteIr {
                path: "/v1".into(),
                cluster: "c1".into(),
            }],
            clusters: vec![ClusterIr {
                name: "c1".into(),
                weight_sum: 1,
            }],
        };
        assert!(validate(&ok).is_ok());
        let bad = ConfigIr {
            routes: vec![],
            clusters: vec![],
        };
        assert!(validate(&bad).is_err());
    }
}
