//! Lab 13-02 — fail-closed delivery default
//!
//! **WHY:** Ledger release tooling must deny by default. Missing approval,
//! unknown status, or any failed gate blocks ship.
//! **WORKED EXAMPLE:** approved=false → Deny; None → Deny; only Some(true)
//! with zero failed gates → Allow.
//! **HARD MODE:** Wipe; rebuild `fail_closed_ship`.
//! NO PAN.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShipStatus {
    Deny { reason: &'static str },
    Allow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipInput {
    pub explicit_approve: Option<bool>,
    pub failed_gates: usize,
    pub pan_scan_clean: bool,
}

/// Legacy façade — identity on bool (still fail-closed when false).
pub fn default_deny(approved: bool) -> bool {
    approved
}

pub fn fail_closed_ship(input: &ShipInput) -> ShipStatus {
    match input.explicit_approve {
        None => ShipStatus::Deny {
            reason: "missing_approval",
        },
        Some(false) => ShipStatus::Deny {
            reason: "explicit_deny",
        },
        Some(true) => {
            if !input.pan_scan_clean {
                ShipStatus::Deny {
                    reason: "pan_scan_failed",
                }
            } else if input.failed_gates > 0 {
                ShipStatus::Deny {
                    reason: "gates_failed",
                }
            } else {
                ShipStatus::Allow
            }
        }
    }
}

pub fn approve_from_votes(votes: &[bool]) -> Option<bool> {
    if votes.is_empty() {
        return None;
    }
    if votes.iter().all(|&v| v) {
        Some(true)
    } else {
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_and_missing_approval() {
        assert!(!default_deny(false));
        assert!(default_deny(true));
        let s = fail_closed_ship(&ShipInput {
            explicit_approve: None,
            failed_gates: 0,
            pan_scan_clean: true,
        });
        assert_eq!(
            s,
            ShipStatus::Deny {
                reason: "missing_approval"
            }
        );
    }

    #[test]
    fn denies_failed_gates_and_pan() {
        assert_eq!(
            fail_closed_ship(&ShipInput {
                explicit_approve: Some(true),
                failed_gates: 2,
                pan_scan_clean: true,
            }),
            ShipStatus::Deny {
                reason: "gates_failed"
            }
        );
        assert_eq!(
            fail_closed_ship(&ShipInput {
                explicit_approve: Some(true),
                failed_gates: 0,
                pan_scan_clean: false,
            }),
            ShipStatus::Deny {
                reason: "pan_scan_failed"
            }
        );
    }

    #[test]
    fn allows_only_when_fully_clear() {
        assert_eq!(
            fail_closed_ship(&ShipInput {
                explicit_approve: Some(true),
                failed_gates: 0,
                pan_scan_clean: true,
            }),
            ShipStatus::Allow
        );
        assert_eq!(approve_from_votes(&[]), None);
        assert_eq!(approve_from_votes(&[true, true]), Some(true));
        assert_eq!(approve_from_votes(&[true, false]), Some(false));
    }
}
