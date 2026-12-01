//! Lab 10-02 — ToBeSignedCertificate fields
//!
//! **WHY:** TBS holds id, craca/crlSeries, validity, appPermissions sketches.
//! **WORKED EXAMPLE:** Build ToBeSigned; reject empty permissions.
//! **HARD MODE:** Wipe; rebuild ToBeSigned alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToBeSigned {
    pub cert_id: String,
    pub craca_id: [u8; 3],
    pub crl_series: u16,
    pub validity_start: u64,
    pub validity_end: u64,
    pub app_permissions: Vec<String>, // opaque PSIDs as strings
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tbs1609Error {
    EmptyId,
    BadValidity,
    NoPermissions,
}

pub fn make_tbs(
    cert_id: &str,
    craca_id: [u8; 3],
    crl_series: u16,
    start: u64,
    end: u64,
    perms: Vec<String>,
) -> Result<ToBeSigned, Tbs1609Error> {
    if cert_id.is_empty() {
        return Err(Tbs1609Error::EmptyId);
    }
    if start >= end {
        return Err(Tbs1609Error::BadValidity);
    }
    if perms.is_empty() {
        return Err(Tbs1609Error::NoPermissions);
    }
    Ok(ToBeSigned {
        cert_id: cert_id.to_string(),
        craca_id,
        crl_series,
        validity_start: start,
        validity_end: end,
        app_permissions: perms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds() {
        let t = make_tbs("c1", [0xAA, 0xBB, 0xCC], 1, 10, 20, vec!["psid-32".into()]).unwrap();
        assert_eq!(t.crl_series, 1);
    }

    #[test]
    fn no_perms_fails() {
        assert_eq!(
            make_tbs("c1", [0; 3], 1, 1, 2, vec![]),
            Err(Tbs1609Error::NoPermissions)
        );
    }
}
