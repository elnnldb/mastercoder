//! Lab 01-01 — Asset record (CMDB sketch)
//!
//! **WHY:** VA starts from an authoritative asset inventory (id, address, criticality, owner).
//! **WORKED EXAMPLE:** `Asset` struct + criticality ordering.
//! **HARD MODE:** Wipe; rebuild Asset + criticality_rank.
//! AUTHORIZED VA ONLY — You only scan systems you own or have written authorization for. Findings are metadata only (plugin/CVE/CVSS/remediation). No exploit PoCs, weaponized plugins, WAF/scanner bypass, or real attack payloads.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Criticality {
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub asset_id: String,
    pub ip: String,
    pub hostname: String,
    pub criticality: Criticality,
    pub owner: String,
}

pub fn criticality_rank(c: Criticality) -> u8 {
    c as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_fields() {
        let a = Asset {
            asset_id: "A-100".into(),
            ip: "10.0.0.10".into(),
            hostname: "web01.lab".into(),
            criticality: Criticality::High,
            owner: "platform".into(),
        };
        assert_eq!(a.asset_id, "A-100");
        assert_eq!(criticality_rank(a.criticality), 3);
    }

    #[test]
    fn criticality_orders() {
        assert!(Criticality::Critical > Criticality::High);
        assert!(Criticality::Low < Criticality::Medium);
    }
}
