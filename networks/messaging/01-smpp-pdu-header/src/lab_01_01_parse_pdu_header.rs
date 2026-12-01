//! Lab 01-01 — Parse SMPP PDU header
//!
//! **WHY:** Every SMPP PDU starts with a 16-byte header (SMPP 3.4/5.0).
//! **WORKED EXAMPLE:** Decode big-endian command_length/id/status/seq.
//! **HARD MODE:** Wipe; rebuild parser.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PduHeader {
    pub command_length: u32,
    pub command_id: u32,
    pub command_status: u32,
    pub sequence_number: u32,
}

pub fn parse_pdu_header(buf: &[u8]) -> Option<PduHeader> {
    if buf.len() < 16 {
        return None;
    }
    Some(PduHeader {
        command_length: u32::from_be_bytes(buf[0..4].try_into().ok()?),
        command_id: u32::from_be_bytes(buf[4..8].try_into().ok()?),
        command_status: u32::from_be_bytes(buf[8..12].try_into().ok()?),
        sequence_number: u32::from_be_bytes(buf[12..16].try_into().ok()?),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sixteen_bytes() {
        let mut buf = [0u8; 16];
        buf[0..4].copy_from_slice(&20u32.to_be_bytes());
        buf[4..8].copy_from_slice(&0x00000004u32.to_be_bytes());
        buf[8..12].copy_from_slice(&0u32.to_be_bytes());
        buf[12..16].copy_from_slice(&7u32.to_be_bytes());
        let h = parse_pdu_header(&buf).unwrap();
        assert_eq!(h.command_length, 20);
        assert_eq!(h.command_id, 0x00000004);
        assert_eq!(h.command_status, 0);
        assert_eq!(h.sequence_number, 7);
    }

    #[test]
    fn rejects_short() {
        assert!(parse_pdu_header(&[0u8; 15]).is_none());
    }
}
