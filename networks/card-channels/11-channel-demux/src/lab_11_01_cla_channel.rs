//! Lab 11-01 — Demux logical channel id from CLA
//! Failure modes: channel-oor · secure-messaging-unset · bad-cla-class

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaView {
    pub channel: u8,
    pub secure_messaging: bool,
    pub command_chaining: bool,
}

pub fn demux_basic_cla(cla: u8) -> Result<ClaView, &'static str> {
    // Basic interindustry: bits b1-b2 = channel (0..3), b3-b4 SM, etc. (simplified)
    if (cla & 0xE0) == 0x00 || (cla & 0xE0) == 0x80 {
        // proprietary or interindustry first nibble patterns — teaching: low 2 bits channel
        let channel = cla & 0x03;
        let sm = (cla & 0x0C) != 0;
        Ok(ClaView {
            channel,
            secure_messaging: sm,
            command_chaining: (cla & 0x10) != 0,
        })
    } else if (cla & 0x40) != 0 {
        // extended logical channels sketch: bits encode 4..19
        let channel = 4 + (cla & 0x0F);
        if channel > 19 {
            return Err("channel-oor");
        }
        Ok(ClaView {
            channel,
            secure_messaging: (cla & 0x20) != 0,
            command_chaining: false,
        })
    } else {
        Err("bad-cla-class")
    }
}

pub fn strip_to_channel0(cla: u8) -> Result<u8, &'static str> {
    let v = demux_basic_cla(cla)?;
    Ok(cla & !0x03 | (if v.channel <= 3 { 0 } else { cla & !0x0F }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_channels() {
        assert_eq!(demux_basic_cla(0x00).unwrap().channel, 0);
        assert_eq!(demux_basic_cla(0x01).unwrap().channel, 1);
        assert_eq!(demux_basic_cla(0x03).unwrap().channel, 3);
        assert!(demux_basic_cla(0x0C).unwrap().secure_messaging);
    }

    #[test]
    fn extended() {
        let v = demux_basic_cla(0x40).unwrap();
        assert_eq!(v.channel, 4);
        assert_eq!(demux_basic_cla(0x4F).unwrap().channel, 19);
        assert_eq!(strip_to_channel0(0x02).unwrap() & 0x03, 0);
    }
}
