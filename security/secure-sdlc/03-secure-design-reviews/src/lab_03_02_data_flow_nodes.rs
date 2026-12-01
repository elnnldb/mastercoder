//! Lab 03-02 — Data-flow nodes + edges
//!
//! **WHY:** Secure design reviews need explicit nodes and labeled flows.
//! **WORKED EXAMPLE:** client → api → db with PII on api→db.
//! **HARD MODE:** Detect missing encryption on sensitive edges.
//! DEFENSIVE ONLY.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: &'static str,
    pub kind: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flow {
    pub from: &'static str,
    pub to: &'static str,
    pub data: &'static str,
    pub encrypted: bool,
}

pub fn sample_dfd() -> (Vec<Node>, Vec<Flow>) {
    let nodes = vec![
        Node {
            id: "client",
            kind: "external",
        },
        Node {
            id: "api",
            kind: "process",
        },
        Node {
            id: "db",
            kind: "store",
        },
    ];
    let flows = vec![
        Flow {
            from: "client",
            to: "api",
            data: "credentials",
            encrypted: true,
        },
        Flow {
            from: "api",
            to: "db",
            data: "pii",
            encrypted: true,
        },
        Flow {
            from: "api",
            to: "db",
            data: "metrics",
            encrypted: false,
        },
    ];
    (nodes, flows)
}

pub fn sensitive_unencrypted(flows: &[Flow]) -> Vec<&Flow> {
    flows
        .iter()
        .filter(|f| matches!(f.data, "credentials" | "pii" | "session_token") && !f.encrypted)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_sensitive_cleartext() {
        let (_, flows) = sample_dfd();
        assert!(sensitive_unencrypted(&flows).is_empty());
    }

    #[test]
    fn detects_cleartext_pii() {
        let bad = Flow {
            from: "api",
            to: "db",
            data: "pii",
            encrypted: false,
        };
        assert_eq!(sensitive_unencrypted(&[bad]).len(), 1);
    }

    #[test]
    fn three_nodes() {
        let (nodes, _) = sample_dfd();
        assert_eq!(nodes.len(), 3);
    }
}
