//! Lab 09-01 — Syslog PRI decode (RFC 5424)
//!
//! **WHY:** PRI splits facility and severity for routing and alert policy.
//! **HARD MODE:** Wipe; rebuild `parse_syslog5424_pri`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyslogPri {
    pub facility: u8,
    pub severity: u8,
}

pub fn parse_syslog5424_pri(buf: &[u8]) -> Result<SyslogPri, &'static str> {
    if buf.first() != Some(&b'<') {
        return Err("missing-lt");
    }
    let end = buf.iter().position(|&b| b == b'>').ok_or("missing-gt")? ;
    let digits = std::str::from_utf8(&buf[1..end]).map_err(|_| "utf8")?;
    let pri: u16 = digits.parse().map_err(|_| "bad-pri")?;
    if pri > 191 {
        return Err("pri-out-of-range");
    }
    let facility = (pri / 8) as u8;
    let severity = (pri % 8) as u8;
    Ok(SyslogPri { facility, severity })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode() {
        let p = parse_syslog5424_pri(b"<134>").unwrap();
        assert_eq!(p.facility, 16);
        assert_eq!(p.severity, 6);
    }
}
