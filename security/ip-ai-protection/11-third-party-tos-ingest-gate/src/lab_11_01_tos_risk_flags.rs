//! Lab 11-01 — ToS risk flags (policy data)
//!
//! **WHY:** Ingest decisions need ToS *policy flags* — not a scrape toolkit.
//! **WORKED EXAMPLE:** TosFlags struct: no_scrape, no_train, attribution_required.
//! **HARD MODE:** Wipe; rebuild TosFlags + risk_score.
//! DEFENSIVE / COMPLIANCE / FAIL-CLOSED IP GATES ONLY — no piracy tools, no DRM circumvention, no model-steal attack kits.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TosFlags {
    pub no_scrape: bool,
    pub no_train: bool,
    pub attribution_required: bool,
}

pub fn risk_score(f: TosFlags) -> u32 {
    let mut s = 0u32;
    if f.no_scrape {
        s += 2;
    }
    if f.no_train {
        s += 2;
    }
    if f.attribution_required {
        s += 1;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_flags() {
        let f = TosFlags {
            no_scrape: true,
            no_train: true,
            attribution_required: true,
        };
        assert_eq!(risk_score(f), 5);
        assert_eq!(
            risk_score(TosFlags {
                no_scrape: false,
                no_train: false,
                attribution_required: false
            }),
            0
        );
    }
}
