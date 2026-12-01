//! Lab 07-02 — Parse Modbus ADU (educational)
//!
//! **WHY:** Parsing validates CRC and extracts function fields — defensive understanding of the wire.
//! **WORKED EXAMPLE:** round-trip build→parse; bad CRC rejected.
//! **HARD MODE:** Wipe; handle exception responses; educational only.
//! Defensive/educational only.

use crate::lab_07_01_modbus_adu_build::crc16_modbus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadHoldingReq {
    pub slave: u8,
    pub address: u16,
    pub quantity: u16,
}

pub fn parse_read_holding(frame: &[u8]) -> Result<ReadHoldingReq, &'static str> {
    if frame.len() < 8 {
        return Err("short frame");
    }
    let (body, crc_bytes) = frame.split_at(frame.len() - 2);
    let crc = u16::from_le_bytes([crc_bytes[0], crc_bytes[1]]);
    if crc16_modbus(body) != crc {
        return Err("bad crc");
    }
    let slave = body[0];
    let fc = body[1];
    if fc != 0x03 {
        return Err("not fc03");
    }
    let address = u16::from_be_bytes([body[2], body[3]]);
    let quantity = u16::from_be_bytes([body[4], body[5]]);
    Ok(ReadHoldingReq { slave, address, quantity })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_07_01_modbus_adu_build::build_read_holding;
    #[test]
    fn parse() {
        let frame = build_read_holding(1, 10, 3);
        let req = parse_read_holding(&frame).unwrap();
        assert_eq!(req, ReadHoldingReq { slave: 1, address: 10, quantity: 3 });
        let mut bad = frame.clone();
        let last = bad.len() - 1;
        bad[last] ^= 0xFF;
        assert!(parse_read_holding(&bad).is_err());
    }
}

