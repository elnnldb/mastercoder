//! Lab 11-01 — ETSI enrollment concepts
//!
//! **WHY:** Enrollment Authority (EA) issues enrollment credentials.
//! **WORKED EXAMPLE:** EnrollmentRequest → EnrollmentCredential sketch.
//! **HARD MODE:** Wipe; rebuild EnrollmentRequest alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnrollmentRequest {
    pub station_id: String,
    pub requested_its_aid: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnrollmentCredential {
    pub station_id: String,
    pub ea_id: String,
    pub serial: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnrollError {
    EmptyStation,
    NoAids,
}

pub fn issue_enrollment(
    req: &EnrollmentRequest,
    ea_id: &str,
    serial: u64,
) -> Result<EnrollmentCredential, EnrollError> {
    if req.station_id.trim().is_empty() {
        return Err(EnrollError::EmptyStation);
    }
    if req.requested_its_aid.is_empty() {
        return Err(EnrollError::NoAids);
    }
    Ok(EnrollmentCredential {
        station_id: req.station_id.clone(),
        ea_id: ea_id.to_string(),
        serial,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues() {
        let req = EnrollmentRequest {
            station_id: "its-9".into(),
            requested_its_aid: vec![36],
        };
        let c = issue_enrollment(&req, "EA-1", 100).unwrap();
        assert_eq!(c.ea_id, "EA-1");
    }

    #[test]
    fn no_aids_fails() {
        let req = EnrollmentRequest {
            station_id: "its-9".into(),
            requested_its_aid: vec![],
        };
        assert_eq!(issue_enrollment(&req, "EA-1", 1), Err(EnrollError::NoAids));
    }
}
