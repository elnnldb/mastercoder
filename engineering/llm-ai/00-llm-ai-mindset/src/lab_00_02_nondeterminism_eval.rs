//! Lab 00-02 — Nondeterminism & eval culture
//!
//! **WHY:** LLM outputs vary; ship with golden evals, not vibes.
//! **WORKED EXAMPLE:** Temperature awareness + eval pass/fail harness sketch.
//! **HARD MODE:** Wipe; rebuild eval verdict helpers.
//! **SAFETY:** Eval for quality/safety gates — not adversarial jailbreak recipes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemperatureMode {
    DeterministicSketch, // temp ≈ 0 — still not bit-identical across vendors
    Creative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalVerdict {
    Pass,
    Fail,
}

pub fn expect_stable_string_equality(mode: TemperatureMode) -> bool {
    // Even "deterministic" sketches must not assume cross-vendor bit identity.
    match mode {
        TemperatureMode::DeterministicSketch => false,
        TemperatureMode::Creative => false,
    }
}

pub fn golden_contains(output: &str, expected_substr: &str) -> EvalVerdict {
    if output.contains(expected_substr) {
        EvalVerdict::Pass
    } else {
        EvalVerdict::Fail
    }
}

pub fn eval_culture_requires_fixtures() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_assume_bit_identical() {
        assert!(!expect_stable_string_equality(
            TemperatureMode::DeterministicSketch
        ));
        assert!(!expect_stable_string_equality(TemperatureMode::Creative));
    }

    #[test]
    fn golden_gate() {
        assert_eq!(
            golden_contains("Paris is the capital of France.", "Paris"),
            EvalVerdict::Pass
        );
        assert_eq!(
            golden_contains("hello", "Paris"),
            EvalVerdict::Fail
        );
    }

    #[test]
    fn fixtures_required() {
        assert!(eval_culture_requires_fixtures());
    }
}
