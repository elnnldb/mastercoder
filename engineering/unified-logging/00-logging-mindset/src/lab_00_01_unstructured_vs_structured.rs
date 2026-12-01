//! Lab 00-01 — Unstructured vs structured
//!
//! **WHY:** Free-form strings cannot be queried or gated reliably.
//! **WORKED EXAMPLE:** Classify log styles; prefer structured records.
//! **HARD MODE:** Wipe; rebuild classification.
//! **FIDELITY:** Teaching sketch — not a logging framework.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogStyle {
    UnstructuredText,
    StructuredFields,
    HybridPrintfJson,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suitability {
    HumanOnly,
    MachineQueryable,
    Ambiguous,
}

pub fn suitability(style: LogStyle) -> Suitability {
    match style {
        LogStyle::UnstructuredText => Suitability::HumanOnly,
        LogStyle::StructuredFields => Suitability::MachineQueryable,
        LogStyle::HybridPrintfJson => Suitability::Ambiguous,
    }
}

pub fn prefer_for_gates(style: LogStyle) -> bool {
    suitability(style) == Suitability::MachineQueryable
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structured_is_machine_queryable() {
        assert_eq!(suitability(LogStyle::StructuredFields), Suitability::MachineQueryable);
        assert!(prefer_for_gates(LogStyle::StructuredFields));
    }

    #[test]
    fn unstructured_is_human_only() {
        assert_eq!(suitability(LogStyle::UnstructuredText), Suitability::HumanOnly);
        assert!(!prefer_for_gates(LogStyle::UnstructuredText));
    }

    #[test]
    fn hybrid_is_ambiguous() {
        assert_eq!(suitability(LogStyle::HybridPrintfJson), Suitability::Ambiguous);
    }
}
