//! Lab 01-02 — Encode SMPP PDU header
//!
//! **WHY:** Builders must emit big-endian header fields matching the wire.
//! **WORKED EXAMPLE:** Encode header then round-trip parse.
//! **HARD MODE:** Wipe; rebuild encoder.

use crate::lab_01_01_parse_pdu_header::{parse_pdu_header, PduHeader};

pub fn encode_pdu_header(h: &PduHeader) -> [u8; 16] {
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&h.command_length.to_be_bytes());
    out[4..8].copy_from_slice(&h.command_id.to_be_bytes());
    out[8..12].copy_from_slice(&h.command_status.to_be_bytes());
    out[12..16].copy_from_slice(&h.sequence_number.to_be_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let h = PduHeader {
            command_length: 32,
            command_id: 0x00000002,
            command_status: 0,
            sequence_number: 42,
        };
        let bytes = encode_pdu_header(&h);
        assert_eq!(parse_pdu_header(&bytes), Some(h));
    }

    #[test]
    fn length_field_is_be() {
        let h = PduHeader {
            command_length: 0x01020304,
            command_id: 0,
            command_status: 0,
            sequence_number: 0,
        };
        let b = encode_pdu_header(&h);
        assert_eq!(&b[0..4], &[0x01, 0x02, 0x03, 0x04]);
    }
}
