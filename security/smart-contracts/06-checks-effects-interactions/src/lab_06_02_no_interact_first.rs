//! Lab 06-02 — Detect effect-after-interaction on call traces
//!
//! **WHY:** The dangerous pattern is external call *then* balance write.
//! Scanners flag Interact before a later Effect regardless of Checks.
//! **WORKED EXAMPLE:** `[Interact, Effect]` → violation; `[Effect, Interact]` ok.
//! **HARD MODE:** Wipe; rebuild TraceEvent scanner + first-interact detector.

use crate::lab_06_01_order::{parse_step, Step};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub interact_index: usize,
    pub effect_index: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceErr {
    Empty,
    UnknownStep { index: usize, label: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceReport {
    pub ok: bool,
    pub violations: Vec<Violation>,
    pub interact_first: bool,
}

pub fn analyze_trace(steps: &[Step]) -> Result<TraceReport, TraceErr> {
    if steps.is_empty() {
        return Err(TraceErr::Empty);
    }
    let mut violations = Vec::new();
    let mut first_interact: Option<usize> = None;
    for (i, s) in steps.iter().enumerate() {
        match s {
            Step::Interact if first_interact.is_none() => first_interact = Some(i),
            Step::Effect => {
                if let Some(ii) = first_interact {
                    if i > ii {
                        violations.push(Violation {
                            interact_index: ii,
                            effect_index: i,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    Ok(TraceReport {
        ok: violations.is_empty() && first_interact != Some(0),
        violations,
        interact_first: first_interact == Some(0),
    })
}

pub fn analyze_strs(steps: &[&str]) -> Result<TraceReport, TraceErr> {
    let mut parsed = Vec::with_capacity(steps.len());
    for (i, s) in steps.iter().enumerate() {
        match parse_step(s) {
            Some(st) => parsed.push(st),
            None => {
                return Err(TraceErr::UnknownStep {
                    index: i,
                    label: (*s).into(),
                })
            }
        }
    }
    analyze_trace(&parsed)
}

/// Compatibility: true when first step is interact.
pub fn interact_first(steps: &[&str]) -> bool {
    steps.first() == Some(&"interact")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_effect_after_interaction() {
        let r = analyze_trace(&[Step::Interact, Step::Effect]).unwrap();
        assert!(!r.ok);
        assert_eq!(r.violations.len(), 1);
        assert!(r.interact_first);
        assert!(interact_first(&["interact", "effect"]));
    }

    #[test]
    fn clean_cei_passes() {
        let r = analyze_strs(&["check", "effect", "interact"]).unwrap();
        assert!(r.ok);
        assert!(r.violations.is_empty());
        assert!(!r.interact_first);
        assert!(!interact_first(&["check", "interact"]));
        assert!(matches!(
            analyze_strs(&["nope"]),
            Err(TraceErr::UnknownStep { .. })
        ));
    }
}
