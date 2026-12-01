//! Lab 11-02 — Ingest allow/deny
//!
//! **WHY:** High ToS risk must fail-closed block automated ingest.
//! **WORKED EXAMPLE:** Deny if no_scrape or no_train; else Review if attribution.
//! **HARD MODE:** Wipe; rebuild IngestDecision + ingest_gate.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

use crate::lab_11_01_tos_risk_flags::TosFlags;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngestDecision {
    Allow,
    Deny,
    Review,
}

pub fn ingest_gate(f: TosFlags) -> IngestDecision {
    if f.no_scrape || f.no_train {
        return IngestDecision::Deny;
    }
    if f.attribution_required {
        return IngestDecision::Review;
    }
    IngestDecision::Allow
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates() {
        assert_eq!(
            ingest_gate(TosFlags {
                no_scrape: true,
                no_train: false,
                attribution_required: false
            }),
            IngestDecision::Deny
        );
        assert_eq!(
            ingest_gate(TosFlags {
                no_scrape: false,
                no_train: false,
                attribution_required: true
            }),
            IngestDecision::Review
        );
        assert_eq!(
            ingest_gate(TosFlags {
                no_scrape: false,
                no_train: false,
                attribution_required: false
            }),
            IngestDecision::Allow
        );
    }
}
