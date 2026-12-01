//! Lab 14-02 — Provider verify
//!
//! **WHY:** Providers replay consumer contracts against a stub router.
//! **WORKED EXAMPLE:** verify a suite of interactions; report failures.
//! **HARD MODE:** rebuild; fail the suite if any interaction fails.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interaction {
    pub method: String,
    pub path: String,
    pub expected_status: u16,
}

#[derive(Debug, Clone)]
pub struct StubProvider {
    pub routes: HashMap<String, u16>, // "METHOD path" -> status
}

impl StubProvider {
    pub fn handle(&self, method: &str, path: &str) -> Option<u16> {
        self.routes.get(&format!("{method} {path}")).copied()
    }
}

pub fn verify_provider(provider: &StubProvider, interactions: &[Interaction]) -> Vec<String> {
    let mut failures = Vec::new();
    for (idx, i) in interactions.iter().enumerate() {
        match provider.handle(&i.method, &i.path) {
            Some(status) if status == i.expected_status => {}
            Some(status) => failures.push(format!("{idx}:status got {status} want {}", i.expected_status)),
            None => failures.push(format!("{idx}:missing route {} {}", i.method, i.path)),
        }
    }
    failures
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suite_green_and_red() {
        let mut routes = HashMap::new();
        routes.insert("GET /health".into(), 200);
        routes.insert("GET /users/1".into(), 200);
        let p = StubProvider { routes };
        let ok = [
            Interaction {
                method: "GET".into(),
                path: "/health".into(),
                expected_status: 200,
            },
            Interaction {
                method: "GET".into(),
                path: "/users/1".into(),
                expected_status: 200,
            },
        ];
        assert!(verify_provider(&p, &ok).is_empty());
        let bad = [Interaction {
            method: "GET".into(),
            path: "/missing".into(),
            expected_status: 200,
        }];
        assert!(!verify_provider(&p, &bad).is_empty());
    }
}
