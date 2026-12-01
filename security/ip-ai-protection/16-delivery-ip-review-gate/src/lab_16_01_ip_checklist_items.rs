//! Lab 16-01 — IP checklist items
//!
//! **WHY:** Release needs a concrete IP checklist, not tribal knowledge.
//! **WORKED EXAMPLE:** ChecklistItem ids + required set completeness.
//! **HARD MODE:** Wipe; rebuild required_items + missing_items.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

pub fn required_items() -> Vec<&'static str> {
    vec![
        "license_compat",
        "training_provenance",
        "output_filter",
        "trade_secret_egress",
        "model_card_restrictions",
        "attribution_sbom",
    ]
}

pub fn missing_items(completed: &[&str]) -> Vec<&'static str> {
    required_items()
        .into_iter()
        .filter(|r| !completed.iter().any(|c| c == r))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_missing() {
        let m = missing_items(&["license_compat", "output_filter"]);
        assert!(m.contains(&"training_provenance"));
        assert_eq!(missing_items(&required_items()[..]).len(), 0);
    }
}
