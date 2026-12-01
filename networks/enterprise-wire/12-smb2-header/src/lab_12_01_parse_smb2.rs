//! Lab 12-01 — SMB2 fixed header (MS-SMB2)
//!
//! **WHY:** ProtocolId and StructureSize are the first integrity checks.
//! **HARD MODE:** Wipe; rebuild `parse_smb2_header`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Smb2Header {
    pub command: u16,
    pub message_id: u64,
}

pub const SMB2_PROTO: [u8; 4] = [0xFE, b'S', b'M', b'B'];

pub fn parse_smb2_header(buf: &[u8]) -> Result<Smb2Header, &'static str> {
    if buf.len() < 64 {
        return Err("short");
    }
    if buf[0..4] != SMB2_PROTO {
        return Err("bad-protocol");
    }
    let structure_size = u16::from_le_bytes([buf[4], buf[5]]);
    if structure_size != 64 {
        return Err("bad-structure-size");
    }
    let command = u16::from_le_bytes([buf[12], buf[13]]);
    let message_id = u64::from_le_bytes([
        buf[24], buf[25], buf[26], buf[27], buf[28], buf[29], buf[30], buf[31],
    ]);
    Ok(Smb2Header { command, message_id })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_stub() {
        let mut b = vec![0u8; 64];
        b[0..4].copy_from_slice(&SMB2_PROTO);
        b[4] = 64;
        b[5] = 0;
        b[12] = 0x03; // tree connect
        let h = parse_smb2_header(&b).unwrap();
        assert_eq!(h.command, 3);
    }
}
