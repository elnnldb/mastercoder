//! Lab 14-01 — Postgres startup message length (FE/BE protocol)
//!
//! **WHY:** Length includes self; must fit buffer before version parse.
//! **HARD MODE:** Wipe; rebuild `parse_startup_message`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartupMsg {
    pub length: i32,
    pub protocol_major: i16,
    pub protocol_minor: i16,
}

pub fn parse_startup_message(buf: &[u8]) -> Result<StartupMsg, &'static str> {
    if buf.len() < 8 {
        return Err("short");
    }
    let length = i32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]);
    if length < 8 {
        return Err("length-too-small");
    }
    if length as usize > buf.len() {
        return Err("length-exceeds-buffer");
    }
    let protocol_major = i16::from_be_bytes([buf[4], buf[5]]);
    let protocol_minor = i16::from_be_bytes([buf[6], buf[7]]);
    Ok(StartupMsg {
        length,
        protocol_major,
        protocol_minor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v3() {
        let buf = [0, 0, 0, 8, 0, 3, 0, 0];
        let s = parse_startup_message(&buf).unwrap();
        assert_eq!(s.protocol_major, 3);
    }
}
