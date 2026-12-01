//! Lab 16-02 — Blocked components list
//!
//! **WHY:** Executives need the names that failed policy, not just counts.
//! **WORKED EXAMPLE:** Filter components where blocked=true → sorted name list.
//! **HARD MODE:** Wipe; rebuild blocked_names.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompStatus {
    pub name: String,
    pub blocked: bool,
}

pub fn blocked_names(rows: &[CompStatus]) -> Vec<String> {
    let mut v: Vec<_> = rows
        .iter()
        .filter(|r| r.blocked)
        .map(|r| r.name.clone())
        .collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_sorted_blocked() {
        let rows = [
            CompStatus {
                name: "zlib".into(),
                blocked: true,
            },
            CompStatus {
                name: "serde".into(),
                blocked: false,
            },
            CompStatus {
                name: "openssl".into(),
                blocked: true,
            },
        ];
        assert_eq!(blocked_names(&rows), vec!["openssl".to_string(), "zlib".to_string()]);
    }
}
