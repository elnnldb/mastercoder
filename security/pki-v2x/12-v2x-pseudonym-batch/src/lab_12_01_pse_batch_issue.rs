//! Lab 12-01 — PSE / authorization ticket batch issue
//!
//! **WHY:** Stations receive batches of short-lived pseudonym certs.
//! **WORKED EXAMPLE:** Issue batch of N opaque ticket ids; reject N=0.
//! **HARD MODE:** Wipe; rebuild issue_batch alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PseBatch {
    pub station_id: String,
    pub ticket_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchError {
    ZeroSize,
    EmptyStation,
}

pub fn issue_batch(station_id: &str, count: usize, prefix: &str) -> Result<PseBatch, BatchError> {
    if station_id.is_empty() {
        return Err(BatchError::EmptyStation);
    }
    if count == 0 {
        return Err(BatchError::ZeroSize);
    }
    let ticket_ids = (0..count).map(|i| format!("{prefix}-{i}")).collect();
    Ok(PseBatch {
        station_id: station_id.to_string(),
        ticket_ids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues_n() {
        let b = issue_batch("veh-1", 3, "pse").unwrap();
        assert_eq!(b.ticket_ids.len(), 3);
        assert_eq!(b.ticket_ids[0], "pse-0");
    }

    #[test]
    fn zero_fails() {
        assert_eq!(issue_batch("veh-1", 0, "pse"), Err(BatchError::ZeroSize));
    }
}
