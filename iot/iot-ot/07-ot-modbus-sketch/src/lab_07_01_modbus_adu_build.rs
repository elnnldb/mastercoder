//! Lab 07-01 — Build Modbus ADU (educational)
//!
//! **WHY:** Educational Modbus ADU: address + PDU + CRC16. For learning framing — not attacking ICS.
//! **WORKED EXAMPLE:** read holding registers request bytes match known pattern.
//! **HARD MODE:** Wipe; document field sizes; never use against systems without authorization.
//! Defensive/educational only.

pub fn crc16_modbus(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= u16::from(b);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xA001;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}

pub fn build_read_holding(slave: u8, address: u16, quantity: u16) -> Vec<u8> {
    let mut adu = vec![slave, 0x03];
    adu.extend_from_slice(&address.to_be_bytes());
    adu.extend_from_slice(&quantity.to_be_bytes());
    let crc = crc16_modbus(&adu);
    adu.extend_from_slice(&crc.to_le_bytes());
    adu
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build() {
        let frame = build_read_holding(1, 0, 2);
        assert_eq!(frame[0], 1);
        assert_eq!(frame[1], 0x03);
        let crc = u16::from_le_bytes([frame[frame.len()-2], frame[frame.len()-1]]);
        assert_eq!(crc16_modbus(&frame[..frame.len()-2]), crc);
    }
}

