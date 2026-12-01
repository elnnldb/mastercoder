//! Lab 01-01 — stage ir
//!
//! **WHY:** Stages are a typed IR, not free-form strings in production gates.
//! **WORKED EXAMPLE:** Enumerate checkout→build→test→scan→sign→deploy.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / AUTHORIZED LAB ONLY — supply-chain policy sketches.


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Checkout,
    Build,
    Test,
    Scan,
    Sign,
    Deploy,
}

pub fn all_stages() -> Vec<Stage> {
    vec![
        Stage::Checkout,
        Stage::Build,
        Stage::Test,
        Stage::Scan,
        Stage::Sign,
        Stage::Deploy,
    ]
}

pub fn stage_name(s: Stage) -> &'static str {
    match s {
        Stage::Checkout => "checkout",
        Stage::Build => "build",
        Stage::Test => "test",
        Stage::Scan => "scan",
        Stage::Sign => "sign",
        Stage::Deploy => "deploy",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_canonical_stages() {
        assert_eq!(all_stages().len(), 6);
        assert_eq!(stage_name(Stage::Sign), "sign");
    }

    #[test]
    fn order_is_pipeline_order() {
        let s = all_stages();
        assert!(s[0] < s[1]);
        assert_eq!(s.last().copied(), Some(Stage::Deploy));
    }
}

