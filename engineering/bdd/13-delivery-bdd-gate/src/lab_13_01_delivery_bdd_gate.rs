//! Lab 13-01 — BDD delivery gate
//!
//! **WHY:** Living docs require registry + flake controls.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone, Copy, Default)]
pub struct BddShipFlags {
    pub gherkin: bool,
    pub registry: bool,
    pub living_doc: bool,
    pub flaky: bool,
    pub ambiguity: bool,
}

pub fn bdd_gate(f: BddShipFlags) -> bool {
    f.gherkin && f.registry && f.living_doc && f.flaky && f.ambiguity
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all() {
        let f = BddShipFlags { gherkin: true, registry: true, living_doc: true, flaky: true, ambiguity: true };
        assert!(bdd_gate(f));
    }
}
