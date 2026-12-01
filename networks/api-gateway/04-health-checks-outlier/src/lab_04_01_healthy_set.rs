//! Lab 04-01 — Healthy set filter
//!
//! **WHY:** LB must only target endpoints passing health checks.
//! **WORKED EXAMPLE:** Filter by Healthy flag.
//! **HARD MODE:** Wipe; rebuild healthy-set filter.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    Healthy,
    Unhealthy,
}

#[derive(Debug, Clone, Copy)]
pub struct Endpoint {
    pub name: &'static str,
    pub health: Health,
}

pub fn healthy_names(eps: &[Endpoint]) -> Vec<&'static str> {
    eps.iter()
        .filter(|e| e.health == Health::Healthy)
        .map(|e| e.name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_unhealthy() {
        let eps = [
            Endpoint { name: "a", health: Health::Healthy },
            Endpoint { name: "b", health: Health::Unhealthy },
            Endpoint { name: "c", health: Health::Healthy },
        ];
        assert_eq!(healthy_names(&eps), vec!["a", "c"]);
    }
}
