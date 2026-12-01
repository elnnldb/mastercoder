//! Lab 13-02 — BDD ready count
//!
//! **WHY:** Checklist helper for partial readiness.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


pub fn ready_count(f: crate::lab_13_01_delivery_bdd_gate::BddShipFlags) -> u8 {
    [f.gherkin, f.registry, f.living_doc, f.flaky, f.ambiguity]
        .into_iter()
        .filter(|b| *b)
        .count() as u8
}

#[cfg(test)]
mod tests {
    use crate::lab_13_01_delivery_bdd_gate::BddShipFlags;
    use super::*;

    #[test]
    fn partial() {
        let f = BddShipFlags { gherkin: true, registry: true, living_doc: false, flaky: true, ambiguity: false };
        assert_eq!(ready_count(f), 3);
    }
}
