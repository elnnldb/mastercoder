//! Lab 13-02 — Deny reasons and ship decision
//!
//! **WHY:** Delivery gates should emit structured deny reasons for CI logs,
//! not a bare false. `ship` is the final bool after reviewing the report.
//! **WORKED EXAMPLE:** missing auth → DenyReport; fix all → ship(true).
//! **HARD MODE:** Wipe; rebuild DenyReport + from_checklist.

use crate::lab_13_01_gate::{Checklist, GateDecision};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenyReport {
    pub allowed: bool,
    pub reasons: Vec<String>,
}

impl DenyReport {
    pub fn from_checklist(c: &Checklist) -> Self {
        match c.evaluate() {
            GateDecision::Release => Self {
                allowed: true,
                reasons: Vec::new(),
            },
            GateDecision::Blocked { missing } => Self {
                allowed: false,
                reasons: missing
                    .into_iter()
                    .map(|m| format!("missing:{m}"))
                    .collect(),
            },
        }
    }

    pub fn merge(mut self, other: DenyReport) -> Self {
        if !other.allowed {
            self.allowed = false;
        }
        self.reasons.extend(other.reasons);
        self.reasons.sort();
        self.reasons.dedup();
        self
    }
}

pub fn ship(ok: bool) -> bool {
    ok
}

pub fn ship_report(r: &DenyReport) -> bool {
    ship(r.allowed)
}

pub fn deny_if(cond: bool, reason: &str) -> DenyReport {
    if cond {
        DenyReport {
            allowed: false,
            reasons: vec![reason.into()],
        }
    } else {
        DenyReport {
            allowed: true,
            reasons: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deny_report_from_partial() {
        assert!(!ship(false));
        let c = Checklist {
            auth: false,
            reentrancy: true,
            erc20: true,
            proxy: true,
        };
        let r = DenyReport::from_checklist(&c);
        assert!(!r.allowed);
        assert!(r.reasons.iter().any(|x| x.contains("auth")));
        assert!(!ship_report(&r));
    }

    #[test]
    fn merge_and_allow() {
        let ok = DenyReport::from_checklist(&Checklist::all_green());
        assert!(ship_report(&ok));
        let d = deny_if(true, "manual:audit-open");
        let merged = ok.merge(d);
        assert!(!merged.allowed);
        assert!(merged.reasons.iter().any(|x| x.contains("audit")));
        assert!(deny_if(false, "x").allowed);
    }
}
