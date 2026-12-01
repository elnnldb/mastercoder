//! Lab 20-02 — PQC migration inventory gate
//!
//! **WHY:** Missed terminators keep classical-only forever (or worse, break).
//! **WORKED EXAMPLE:** TLS + VPN + code-sign must all be listed before cutover.
//! **HARD MODE:** Wipe; add owner + last-reviewed fields.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub kind: String, // tls | vpn | codesign
}

pub fn inventory_complete(assets: &[Asset], required_kinds: &[&str]) -> bool {
    required_kinds.iter().all(|k| assets.iter().any(|a| a.kind == *k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete() {
        let assets = vec![
            Asset { name: "edge".into(), kind: "tls".into() },
            Asset { name: "wg".into(), kind: "vpn".into() },
            Asset { name: "sig".into(), kind: "codesign".into() },
        ];
        assert!(inventory_complete(&assets, &["tls", "vpn", "codesign"]));
    }

    #[test]
    fn missing_vpn() {
        let assets = vec![
            Asset { name: "edge".into(), kind: "tls".into() },
            Asset { name: "sig".into(), kind: "codesign".into() },
        ];
        assert!(!inventory_complete(&assets, &["tls", "vpn", "codesign"]));
    }
}
