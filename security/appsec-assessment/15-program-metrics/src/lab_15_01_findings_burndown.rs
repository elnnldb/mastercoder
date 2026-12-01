//! Lab 15-01 — Findings burndown
//!
//! **WHY:** Program health tracks open findings over time (burndown), not vanity scan counts.
//! **WORKED EXAMPLE:** weekly open-count series + delta.
//! **HARD MODE:** Wipe; rebuild burndown + net change.
//! AUTHORIZED ASSESSMENT ONLY — You only assess systems you own or have written authorization for.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BurndownPoint {
    pub week: String,
    pub open_findings: u32,
}

pub fn net_change(series: &[BurndownPoint]) -> Option<i32> {
    if series.len() < 2 {
        return None;
    }
    let first = series.first()?.open_findings as i32;
    let last = series.last()?.open_findings as i32;
    Some(last - first)
}

pub fn sample_series() -> Vec<BurndownPoint> {
    vec![
        BurndownPoint {
            week: "2026-W01".into(),
            open_findings: 12,
        },
        BurndownPoint {
            week: "2026-W02".into(),
            open_findings: 9,
        },
        BurndownPoint {
            week: "2026-W03".into(),
            open_findings: 5,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burns_down() {
        let s = sample_series();
        assert_eq!(net_change(&s), Some(-7));
    }

    #[test]
    fn short_series() {
        assert_eq!(
            net_change(&[BurndownPoint {
                week: "2026-W01".into(),
                open_findings: 3
            }]),
            None
        );
    }
}
