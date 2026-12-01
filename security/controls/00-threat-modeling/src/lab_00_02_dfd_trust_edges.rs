//! Lab 00-02 — DFD trust-boundary edges
//!
//! **WHY:** Trust boundaries show where validation and auth must happen.
//! **WORKED EXAMPLE:** browser→api crosses Internet; api→db is internal.
//! **HARD MODE:** Rebuild edge classifier without looking.
//! DEFENSIVE ONLY.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone { Internet, Dmz, App, Data }

#[derive(Debug, Clone)]
pub struct Edge {
    pub src: Zone,
    pub dst: Zone,
    pub label: &'static str,
}

pub fn crosses_trust_boundary(edge: &Edge) -> bool {
    edge.src != edge.dst
}

pub fn required_controls(edge: &Edge) -> BTreeSet<&'static str> {
    let mut ctrls = BTreeSet::new();
    if crosses_trust_boundary(edge) {
        ctrls.insert("authn");
        ctrls.insert("input_validation");
        if edge.src == Zone::Internet || edge.dst == Zone::Internet {
            ctrls.insert("tls");
            ctrls.insert("rate_limit");
        }
        if edge.dst == Zone::Data {
            ctrls.insert("least_privilege_db");
        }
    }
    ctrls
}

pub fn sample_edges() -> Vec<Edge> {
    vec![
        Edge { src: Zone::Internet, dst: Zone::Dmz, label: "browser_to_edge" },
        Edge { src: Zone::Dmz, dst: Zone::App, label: "edge_to_api" },
        Edge { src: Zone::App, dst: Zone::Data, label: "api_to_db" },
        Edge { src: Zone::App, dst: Zone::App, label: "svc_to_svc" },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_boundary() {
        let edges: std::collections::HashMap<_, _> =
            sample_edges().into_iter().map(|e| (e.label, e)).collect();
        assert!(crosses_trust_boundary(&edges["browser_to_edge"]));
        assert!(!crosses_trust_boundary(&edges["svc_to_svc"]));
    }

    #[test]
    fn internet_needs_tls() {
        let e = sample_edges().into_iter().find(|x| x.src == Zone::Internet).unwrap();
        let c = required_controls(&e);
        assert!(c.contains("tls"));
        assert!(c.contains("rate_limit"));
    }

    #[test]
    fn data_edge_least_privilege() {
        let e = sample_edges().into_iter().find(|x| x.dst == Zone::Data).unwrap();
        assert!(required_controls(&e).contains("least_privilege_db"));
    }
}
