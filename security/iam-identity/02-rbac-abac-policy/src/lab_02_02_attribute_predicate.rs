//! Lab 02-02 — Attribute predicate (ABAC sketch)
//!
//! **WHY:** Role alone is coarse; attributes gate resource access.
//! **WORKED EXAMPLE:** Allow if dept matches AND clearance >= required.
//! **HARD MODE:** Wipe; rebuild Attrs + abac_allow.
//! DEFENSIVE / GATES / VALIDATE / FAIL-CLOSED / LIFECYCLE ONLY — no credential stuffing, token theft PoCs, KYC fraud, or MFA bypass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attrs {
    pub dept: String,
    pub clearance: u8,
}

pub fn abac_allow(subject: &Attrs, resource_dept: &str, min_clearance: u8) -> Result<(), &'static str> {
    if subject.dept != resource_dept {
        return Err("dept_mismatch");
    }
    if subject.clearance < min_clearance {
        return Err("clearance_too_low");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dept_and_clearance() {
        let s = Attrs {
            dept: "eng".into(),
            clearance: 3,
        };
        assert!(abac_allow(&s, "eng", 2).is_ok());
        assert!(abac_allow(&s, "hr", 2).is_err());
        assert!(abac_allow(&s, "eng", 4).is_err());
    }
}
