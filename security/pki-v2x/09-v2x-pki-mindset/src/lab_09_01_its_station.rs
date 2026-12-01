//! Lab 09-01 — ITS station
//!
//! **WHY:** V2X PKI issues credentials to stations, not browsers.
//! **WORKED EXAMPLE:** StationId + StationType; reject empty id.
//! **HARD MODE:** Wipe; rebuild ItsStation alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationType {
    Vehicle,
    Roadside,
    Central,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItsStation {
    pub id: String,
    pub kind: StationType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StationError {
    EmptyId,
}

pub fn register_station(id: &str, kind: StationType) -> Result<ItsStation, StationError> {
    if id.trim().is_empty() {
        return Err(StationError::EmptyId);
    }
    Ok(ItsStation {
        id: id.to_string(),
        kind,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_vehicle() {
        let s = register_station("veh-001", StationType::Vehicle).unwrap();
        assert_eq!(s.kind, StationType::Vehicle);
    }

    #[test]
    fn empty_id_fails() {
        assert_eq!(
            register_station("  ", StationType::Roadside),
            Err(StationError::EmptyId)
        );
    }
}
