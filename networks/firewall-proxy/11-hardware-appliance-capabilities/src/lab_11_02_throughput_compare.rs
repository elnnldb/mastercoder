//! Lab 11-02 — Throughput capability compare
//!
//! **WHY:** Pick the smallest appliance that meets a throughput floor.
//! **WORKED EXAMPLE:** Filter catalog by Gbps + required offload.
//! **HARD MODE:** Wipe; rebuild `select_models`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_11_01_asic_catalog::{catalog, ApplianceCaps, Offload};

pub fn select_models(min_gbps: u32, need: Offload) -> Vec<String> {
    catalog()
        .into_iter()
        .filter(|a| a.max_fw_throughput_gbps >= min_gbps && a.supports(need))
        .map(|a| a.model)
        .collect()
}

pub fn max_throughput(items: &[ApplianceCaps]) -> u32 {
    items.iter().map(|a| a.max_fw_throughput_gbps).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_tls_capable() {
        let models = select_models(100, Offload::Tls);
        assert_eq!(models, vec!["dc-chassis".to_string()]);
    }

    #[test]
    fn max_in_catalog() {
        assert_eq!(max_throughput(&catalog()), 200);
    }
}
