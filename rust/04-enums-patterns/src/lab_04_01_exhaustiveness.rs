//! Lab 04-01 — Exhaustiveness
//!
//! **WHY:** Enums are closed tagged unions. Exhaustive `match` means adding a variant **breaks the build** — that is a feature. A wildcard `_` silences that alarm and is how production quietly handles new states wrong.
//!
//! **WORKED EXAMPLE:** `next(Red)` → `Green`; `label(Green)` → `"go"`. Skip `_` so rustc forces you to update every arm when you add `TrafficLight::Flash`.
//!
//! **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

/// Cycle: Red → Green → Yellow → Red
pub fn next(light: TrafficLight) -> TrafficLight {
    match light {
        TrafficLight::Red => TrafficLight::Green,
        TrafficLight::Green => TrafficLight::Yellow,
        TrafficLight::Yellow => TrafficLight::Red,
    }
}

/// No wildcard — every variant named.
pub fn label(light: TrafficLight) -> &'static str {
    match light {
        TrafficLight::Red => "stop",
        TrafficLight::Green => "go",
        TrafficLight::Yellow => "caution",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle() {
        use TrafficLight::*;
        assert_eq!(next(Red), Green);
        assert_eq!(next(Green), Yellow);
        assert_eq!(next(Yellow), Red);
    }

    #[test]
    fn labels() {
        assert_eq!(label(TrafficLight::Red), "stop");
        assert_eq!(label(TrafficLight::Green), "go");
        assert_eq!(label(TrafficLight::Yellow), "caution");
    }
}
