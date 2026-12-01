//! Lab 03-01 — submit_sm destination + short_message
//!
//! **WHY:** submit_sm delivers text to a destination_addr (SMPP).
//! **WORKED EXAMPLE:** Hold dest + payload; enforce SM length ≤ 254 for sketch.
//! **HARD MODE:** Wipe; rebuild validation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubmitSmCore {
    pub destination_addr: String,
    pub short_message: Vec<u8>,
}

pub fn validate_submit_core(core: &SubmitSmCore) -> Result<(), &'static str> {
    if core.destination_addr.is_empty() {
        return Err("empty destination_addr");
    }
    if core.short_message.len() > 254 {
        return Err("short_message too long");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid() {
        let c = SubmitSmCore {
            destination_addr: "15551234567".into(),
            short_message: b"hello".to_vec(),
        };
        assert!(validate_submit_core(&c).is_ok());
    }

    #[test]
    fn rejects_empty_dest_or_oversized() {
        let empty = SubmitSmCore {
            destination_addr: String::new(),
            short_message: b"x".to_vec(),
        };
        assert!(validate_submit_core(&empty).is_err());
        let big = SubmitSmCore {
            destination_addr: "1".into(),
            short_message: vec![0; 255],
        };
        assert!(validate_submit_core(&big).is_err());
    }
}
