//! Lab 11-01 — ASIC / offload capability catalog
//!
//! **WHY:** Appliance selection depends on hardware offload features.
//! **WORKED EXAMPLE:** Structured capability catalog (vendor-neutral).
//! **HARD MODE:** Wipe; rebuild `ApplianceCaps` + feature query.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Offload {
    Acl,
    Nat,
    Ipsec,
    Tls,
    None,
}

#[derive(Debug, Clone)]
pub struct ApplianceCaps {
    pub model: String,
    pub asic_family: String,
    pub offloads: Vec<Offload>,
    pub max_fw_throughput_gbps: u32,
}

impl ApplianceCaps {
    pub fn supports(&self, feature: Offload) -> bool {
        self.offloads.contains(&feature)
    }
}

pub fn catalog() -> Vec<ApplianceCaps> {
    vec![
        ApplianceCaps {
            model: "edge-1u".into(),
            asic_family: "np-a".into(),
            offloads: vec![Offload::Acl, Offload::Nat],
            max_fw_throughput_gbps: 40,
        },
        ApplianceCaps {
            model: "dc-chassis".into(),
            asic_family: "np-b".into(),
            offloads: vec![Offload::Acl, Offload::Nat, Offload::Ipsec, Offload::Tls],
            max_fw_throughput_gbps: 200,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_features() {
        let c = catalog();
        assert!(c[0].supports(Offload::Acl));
        assert!(!c[0].supports(Offload::Tls));
        assert!(c[1].supports(Offload::Tls));
    }
}
