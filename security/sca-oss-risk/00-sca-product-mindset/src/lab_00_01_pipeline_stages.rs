//! Lab 00-01 — SCA pipeline stages
//!
//! **WHY:** SCA products are a pipeline, not a single scanner call.
//! **WORKED EXAMPLE:** Ordered stages Inventory → Match → Policy → Gate.
//! **HARD MODE:** Wipe; rebuild Stage + pipeline_order + next_after.
//! DEFENSIVE PRODUCT ENGINEERING ONLY — no exploit kits, no pirate license bypass, no malware.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Inventory,
    Match,
    Policy,
    Gate,
}

pub fn pipeline_order() -> [Stage; 4] {
    [Stage::Inventory, Stage::Match, Stage::Policy, Stage::Gate]
}

pub fn next_after(s: Stage) -> Option<Stage> {
    match s {
        Stage::Inventory => Some(Stage::Match),
        Stage::Match => Some(Stage::Policy),
        Stage::Policy => Some(Stage::Gate),
        Stage::Gate => None,
    }
}

pub fn stage_index(s: Stage) -> usize {
    pipeline_order().iter().position(|&x| x == s).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_is_inventory_to_gate() {
        assert_eq!(
            pipeline_order(),
            [Stage::Inventory, Stage::Match, Stage::Policy, Stage::Gate]
        );
        assert_eq!(next_after(Stage::Inventory), Some(Stage::Match));
        assert_eq!(next_after(Stage::Gate), None);
    }

    #[test]
    fn indices_increase() {
        assert!(stage_index(Stage::Inventory) < stage_index(Stage::Gate));
    }
}
