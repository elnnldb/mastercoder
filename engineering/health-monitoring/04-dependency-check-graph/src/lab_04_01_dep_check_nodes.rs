//! Lab 04-01 — DB/cache/queue check nodes
//!
//! **WHY:** Service health is a graph of dependency checks.
//! **WORKED EXAMPLE:** Typed DepKind nodes with ok/fail status.
//! **HARD MODE:** Wipe; rebuild DepCheck.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepKind {
    Db,
    Cache,
    Queue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepCheck {
    pub kind: DepKind,
    pub name: String,
    pub ok: bool,
    pub critical: bool,
}

pub fn check_nodes(checks: &[DepCheck]) -> Vec<&str> {
    checks.iter().map(|c| c.name.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_dep_names() {
        let checks = vec![
            DepCheck {
                kind: DepKind::Db,
                name: "postgres".into(),
                ok: true,
                critical: true,
            },
            DepCheck {
                kind: DepKind::Cache,
                name: "redis".into(),
                ok: true,
                critical: false,
            },
            DepCheck {
                kind: DepKind::Queue,
                name: "nats".into(),
                ok: false,
                critical: true,
            },
        ];
        assert_eq!(check_nodes(&checks), vec!["postgres", "redis", "nats"]);
    }
}
