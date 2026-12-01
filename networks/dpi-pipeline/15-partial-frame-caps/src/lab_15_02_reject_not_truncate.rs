//! Lab 15-02 — Reject oversize; do not truncate
//!
//! **WHY:** Silent truncate corrupts L7 and hides attacks.
//! **WORKED EXAMPLE:** Policy returns full frame or error — never sliced body.
//! **HARD MODE:** Wipe; rebuild `admit_frame`.
//! AUTHORIZED LAB ONLY — reject ≠ truncate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdmitError {
    Oversize { len: usize, max_pdu: usize },
}

pub fn admit_frame<'a>(frame: &'a [u8], max_pdu: usize) -> Result<&'a [u8], AdmitError> {
    if frame.len() > max_pdu {
        return Err(AdmitError::Oversize {
            len: frame.len(),
            max_pdu,
        });
    }
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_instead_of_truncating() {
        let frame = vec![0u8; 100];
        assert_eq!(admit_frame(&frame, 100).unwrap().len(), 100);
        let err = admit_frame(&frame, 50).unwrap_err();
        assert_eq!(err, AdmitError::Oversize { len: 100, max_pdu: 50 });
        // ensure we did not return a truncated ok slice
        assert!(admit_frame(&frame, 50).is_err());
    }
}
