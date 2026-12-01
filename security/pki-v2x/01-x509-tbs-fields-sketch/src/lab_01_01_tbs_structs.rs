//! Lab 01-01 — TBSCertificate field structs
//!
//! **WHY:** You must name the fields before you can validate them.
//! **WORKED EXAMPLE:** Build TbsCertificate; reject empty serial or inverted validity.
//! **HARD MODE:** Wipe; rebuild Validity + TbsCertificate alone.
//! DEFENSIVE / VALIDATE / FAIL-CLOSED ONLY — no private-key extraction, CA compromise, cert forgery, or V2X misbehavior attacks.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validity {
    pub not_before: u64, // unix-ish sketch seconds
    pub not_after: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TbsCertificate {
    pub version: u8, // 0=v1, 1=v2, 2=v3
    pub serial: Vec<u8>,
    pub issuer: String,
    pub subject: String,
    pub validity: Validity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TbsError {
    EmptySerial,
    BadValidity,
    BadVersion,
}

pub fn build_tbs(
    version: u8,
    serial: Vec<u8>,
    issuer: &str,
    subject: &str,
    not_before: u64,
    not_after: u64,
) -> Result<TbsCertificate, TbsError> {
    if version > 2 {
        return Err(TbsError::BadVersion);
    }
    if serial.is_empty() {
        return Err(TbsError::EmptySerial);
    }
    if not_before >= not_after {
        return Err(TbsError::BadValidity);
    }
    Ok(TbsCertificate {
        version,
        serial,
        issuer: issuer.to_string(),
        subject: subject.to_string(),
        validity: Validity { not_before, not_after },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_v3() {
        let t = build_tbs(2, vec![0x01, 0x02], "CN=I", "CN=S", 100, 200).unwrap();
        assert_eq!(t.version, 2);
        assert_eq!(t.serial, vec![0x01, 0x02]);
    }

    #[test]
    fn empty_serial_fails() {
        assert_eq!(
            build_tbs(2, vec![], "CN=I", "CN=S", 1, 2),
            Err(TbsError::EmptySerial)
        );
    }

    #[test]
    fn inverted_validity_fails() {
        assert_eq!(
            build_tbs(2, vec![1], "CN=I", "CN=S", 50, 40),
            Err(TbsError::BadValidity)
        );
    }
}
