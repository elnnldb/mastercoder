//! Lab 03-01 — Trust boundary inventory
//!
//! **WHY:** Design review starts by naming where trust changes.
//! **WORKED EXAMPLE:** browser→edge and edge→db are boundaries; same-process helpers are not.
//! **HARD MODE:** Rebuild is_boundary from zone pairs.
//! DEFENSIVE ONLY — secure design phase.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone {
    Internet,
    Edge,
    App,
    Data,
    Admin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: Zone,
    pub to: Zone,
    pub channel: &'static str,
}

pub fn is_trust_boundary(e: &Edge) -> bool {
    e.from != e.to
}

pub fn inventory() -> Vec<Edge> {
    vec![
        Edge {
            from: Zone::Internet,
            to: Zone::Edge,
            channel: "https",
        },
        Edge {
            from: Zone::Edge,
            to: Zone::App,
            channel: "mTLS",
        },
        Edge {
            from: Zone::App,
            to: Zone::Data,
            channel: "sql_tls",
        },
        Edge {
            from: Zone::App,
            to: Zone::App,
            channel: "inproc_helper",
        },
        Edge {
            from: Zone::Admin,
            to: Zone::App,
            channel: "admin_vpn",
        },
    ]
}

pub fn boundaries_only() -> Vec<Edge> {
    inventory().into_iter().filter(|e| is_trust_boundary(e)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inproc_not_boundary() {
        let e = Edge {
            from: Zone::App,
            to: Zone::App,
            channel: "inproc_helper",
        };
        assert!(!is_trust_boundary(&e));
    }

    #[test]
    fn four_boundaries() {
        assert_eq!(boundaries_only().len(), 4);
        assert!(boundaries_only()
            .iter()
            .any(|e| e.channel == "https" && e.from == Zone::Internet));
    }
}
