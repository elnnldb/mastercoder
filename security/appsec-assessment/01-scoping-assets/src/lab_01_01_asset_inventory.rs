//! Lab 01-01 — Asset inventory
//!
//! **WHY:** Assessment scoping starts with a durable inventory of systems and data classes.
//! **WORKED EXAMPLE:** sample inventory + query by minimum criticality.
//! **HARD MODE:** Wipe; rebuild inventory filter from Asset fields alone.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Criticality {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub id: String,
    pub name: String,
    pub owner: String,
    pub data_class: String,
    pub criticality: Criticality,
    pub in_scope: bool,
}

pub fn sample_inventory() -> Vec<Asset> {
    vec![
        Asset {
            id: "A1".into(),
            name: "customer-api".into(),
            owner: "platform".into(),
            data_class: "PII".into(),
            criticality: Criticality::Critical,
            in_scope: true,
        },
        Asset {
            id: "A2".into(),
            name: "marketing-site".into(),
            owner: "growth".into(),
            data_class: "Public".into(),
            criticality: Criticality::Low,
            in_scope: true,
        },
        Asset {
            id: "A3".into(),
            name: "legacy-intranet".into(),
            owner: "it".into(),
            data_class: "Internal".into(),
            criticality: Criticality::Medium,
            in_scope: false,
        },
    ]
}

pub fn by_min_criticality(assets: &[Asset], min: Criticality) -> Vec<&Asset> {
    assets.iter().filter(|a| a.criticality >= min).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_has_three() {
        assert_eq!(sample_inventory().len(), 3);
    }

    #[test]
    fn high_and_above() {
        let inv = sample_inventory();
        let high = by_min_criticality(&inv, Criticality::High);
        assert_eq!(high.len(), 1);
        assert_eq!(high[0].id, "A1");
    }
}
