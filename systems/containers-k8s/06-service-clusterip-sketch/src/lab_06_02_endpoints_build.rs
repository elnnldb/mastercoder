//! Lab 06-02 — Endpoints build
//!
//! **WHY:** Endpoints list ready pods that match the Service selector.
//! **WORKED EXAMPLE:** Filter by labels + ready; emit ip:port targets.
//! **HARD MODE:** Wipe; rebuild endpoints_for_service.

use std::collections::BTreeMap;

pub type Labels = BTreeMap<String, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pod {
    pub name: String,
    pub ip: String,
    pub labels: Labels,
    pub ready: bool,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub ip: String,
    pub port: u16,
    pub pod_name: String,
}

pub fn selector_matches(selector: &Labels, pod_labels: &Labels) -> bool {
    !selector.is_empty() && selector.iter().all(|(k, v)| pod_labels.get(k) == Some(v))
}

pub fn endpoints_for_service(selector: &Labels, pods: &[Pod]) -> Vec<Endpoint> {
    let mut out = Vec::new();
    for p in pods {
        if p.ready && selector_matches(selector, &p.labels) && p.port != 0 {
            out.push(Endpoint {
                ip: p.ip.clone(),
                port: p.port,
                pod_name: p.name.clone(),
            });
        }
    }
    out.sort_by(|a, b| a.pod_name.cmp(&b.pod_name));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(pairs: &[(&str, &str)]) -> Labels {
        pairs.iter().map(|(k, v)| ((*k).into(), (*v).into())).collect()
    }

    #[test]
    fn only_ready_matching_pods() {
        let sel = labels(&[("app", "web")]);
        let pods = vec![
            Pod {
                name: "web-a".into(),
                ip: "10.0.0.1".into(),
                labels: labels(&[("app", "web")]),
                ready: true,
                port: 8080,
            },
            Pod {
                name: "web-b".into(),
                ip: "10.0.0.2".into(),
                labels: labels(&[("app", "web")]),
                ready: false,
                port: 8080,
            },
            Pod {
                name: "api".into(),
                ip: "10.0.0.3".into(),
                labels: labels(&[("app", "api")]),
                ready: true,
                port: 8080,
            },
        ];
        let eps = endpoints_for_service(&sel, &pods);
        assert_eq!(eps.len(), 1);
        assert_eq!(eps[0].pod_name, "web-a");
        assert_eq!(eps[0].port, 8080);
    }

    #[test]
    fn empty_when_none_ready() {
        let sel = labels(&[("app", "web")]);
        let pods = vec![Pod {
            name: "web-a".into(),
            ip: "10.0.0.1".into(),
            labels: labels(&[("app", "web")]),
            ready: false,
            port: 8080,
        }];
        assert!(endpoints_for_service(&sel, &pods).is_empty());
    }

    #[test]
    fn sorted_by_pod_name() {
        let sel = labels(&[("app", "web")]);
        let pods = vec![
            Pod {
                name: "web-b".into(),
                ip: "10.0.0.2".into(),
                labels: labels(&[("app", "web")]),
                ready: true,
                port: 80,
            },
            Pod {
                name: "web-a".into(),
                ip: "10.0.0.1".into(),
                labels: labels(&[("app", "web")]),
                ready: true,
                port: 80,
            },
        ];
        let eps = endpoints_for_service(&sel, &pods);
        assert_eq!(eps[0].pod_name, "web-a");
        assert_eq!(eps[1].pod_name, "web-b");
    }
}
