//! Lab 13-02 — fail-closed ship decision
//!
//! **WHY:** Release automation must default to deny. Unknown/partial
//! approvals never ship; only explicit unanimous approve ships.
//! **WORKED EXAMPLE:** approved=false → Deny; empty reviewers → Deny;
//! one reject among approvers → Deny.
//! **HARD MODE:** Wipe; rebuild `ship_decision`.
//! DEFENSIVE LAB — CI gate sketch.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShipErr {
    NotApproved,
    NoReviewers,
    ReviewerRejected { who: String },
    ChecklistIncomplete { missing: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub reviewer: String,
    pub approve: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShipRequest {
    pub approved_flag: bool,
    pub reviews: Vec<Review>,
    pub checklist_total: usize,
    pub checklist_passed: usize,
}

pub fn ship(ok: bool) -> bool {
    ok
}

pub fn ship_decision(req: &ShipRequest) -> Result<(), ShipErr> {
    if !req.approved_flag {
        return Err(ShipErr::NotApproved);
    }
    if req.reviews.is_empty() {
        return Err(ShipErr::NoReviewers);
    }
    for r in &req.reviews {
        if !r.approve {
            return Err(ShipErr::ReviewerRejected {
                who: r.reviewer.clone(),
            });
        }
    }
    if req.checklist_passed < req.checklist_total {
        return Err(ShipErr::ChecklistIncomplete {
            missing: req.checklist_total.saturating_sub(req.checklist_passed),
        });
    }
    Ok(())
}

/// Default deny: only explicit true ships.
pub fn default_deny(approved: Option<bool>) -> bool {
    matches!(approved, Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rev(who: &str, ok: bool) -> Review {
        Review {
            reviewer: who.into(),
            approve: ok,
        }
    }

    #[test]
    fn fail_closed_defaults() {
        assert!(!ship(false));
        assert!(ship(true));
        assert!(!default_deny(None));
        assert!(!default_deny(Some(false)));
        assert!(default_deny(Some(true)));
    }

    #[test]
    fn requires_flag_reviewers_and_checklist() {
        let bad = ShipRequest {
            approved_flag: false,
            reviews: vec![rev("a", true)],
            checklist_total: 3,
            checklist_passed: 3,
        };
        assert_eq!(ship_decision(&bad), Err(ShipErr::NotApproved));

        let no_rev = ShipRequest {
            approved_flag: true,
            reviews: vec![],
            checklist_total: 1,
            checklist_passed: 1,
        };
        assert_eq!(ship_decision(&no_rev), Err(ShipErr::NoReviewers));

        let rejected = ShipRequest {
            approved_flag: true,
            reviews: vec![rev("alice", true), rev("bob", false)],
            checklist_total: 2,
            checklist_passed: 2,
        };
        assert!(matches!(
            ship_decision(&rejected),
            Err(ShipErr::ReviewerRejected { .. })
        ));
    }

    #[test]
    fn unanimous_and_complete_ships() {
        let ok = ShipRequest {
            approved_flag: true,
            reviews: vec![rev("a", true), rev("b", true)],
            checklist_total: 5,
            checklist_passed: 5,
        };
        assert!(ship_decision(&ok).is_ok());

        let incomplete = ShipRequest {
            checklist_passed: 4,
            ..ok.clone()
        };
        assert_eq!(
            ship_decision(&incomplete),
            Err(ShipErr::ChecklistIncomplete { missing: 1 })
        );
    }
}
