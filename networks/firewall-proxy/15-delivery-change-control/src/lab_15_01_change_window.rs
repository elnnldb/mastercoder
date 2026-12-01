//! Lab 15-01 — Change window gate
//!
//! **WHY:** Firewall changes belong inside approved windows.
//! **WORKED EXAMPLE:** Gate deploy by window + ticket.
//! **HARD MODE:** Wipe; rebuild `change_allowed`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone)]
pub struct ChangeRequest {
    pub ticket_id: String,
    pub approved: bool,
    pub in_window: bool,
    pub peer_reviewed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeError {
    MissingTicket,
    NotApproved,
    OutsideWindow,
    NeedsPeerReview,
}

pub fn change_allowed(req: &ChangeRequest) -> Result<(), ChangeError> {
    if req.ticket_id.trim().is_empty() {
        return Err(ChangeError::MissingTicket);
    }
    if !req.approved {
        return Err(ChangeError::NotApproved);
    }
    if !req.in_window {
        return Err(ChangeError::OutsideWindow);
    }
    if !req.peer_reviewed {
        return Err(ChangeError::NeedsPeerReview);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_req() -> ChangeRequest {
        ChangeRequest {
            ticket_id: "CHG-100".into(),
            approved: true,
            in_window: true,
            peer_reviewed: true,
        }
    }

    #[test]
    fn green_path() {
        assert_eq!(change_allowed(&ok_req()), Ok(()));
    }

    #[test]
    fn blocks_outside_window() {
        let mut r = ok_req();
        r.in_window = false;
        assert_eq!(change_allowed(&r), Err(ChangeError::OutsideWindow));
    }
}
