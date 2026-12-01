//! Lab 11-02 — Authorization ticket fields
//!
//! **WHY:** AA issues authorization tickets with SSP / geographic limits as data.
//! **WORKED EXAMPLE:** AuthTicket with ssp + region sketch; reject empty ssp.
//! **HARD MODE:** Wipe; rebuild AuthTicket alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthTicket {
    pub ticket_id: String,
    pub ssp: Vec<u8>, // service specific permissions opaque
    pub region_code: u16,
    pub validity_end: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TicketError {
    EmptyId,
    EmptySsp,
}

pub fn make_ticket(
    ticket_id: &str,
    ssp: Vec<u8>,
    region_code: u16,
    validity_end: u64,
) -> Result<AuthTicket, TicketError> {
    if ticket_id.is_empty() {
        return Err(TicketError::EmptyId);
    }
    if ssp.is_empty() {
        return Err(TicketError::EmptySsp);
    }
    Ok(AuthTicket {
        ticket_id: ticket_id.to_string(),
        ssp,
        region_code,
        validity_end,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ticket() {
        let t = make_ticket("at-1", vec![0x01, 0x02], 33, 999).unwrap();
        assert_eq!(t.region_code, 33);
    }

    #[test]
    fn empty_ssp_fails() {
        assert_eq!(make_ticket("at-1", vec![], 1, 1), Err(TicketError::EmptySsp));
    }
}
