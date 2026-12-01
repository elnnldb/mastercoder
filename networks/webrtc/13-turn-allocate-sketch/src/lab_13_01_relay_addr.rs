//! Lab 13-01 — relay addr
//!
//! **WHY:** TURN Allocate returns a relayed transport address.
//! **WORKED EXAMPLE:** Model relay ip/port fields.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelayAddr {
    pub ip: String,
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocError {
    EmptyIp,
    BadPort,
}

pub fn relay_addr(ip: &str, port: u16) -> Result<RelayAddr, AllocError> {
    if ip.is_empty() {
        return Err(AllocError::EmptyIp);
    }
    if port == 0 {
        return Err(AllocError::BadPort);
    }
    Ok(RelayAddr {
        ip: ip.into(),
        port,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_relay() {
        let r = relay_addr("203.0.113.5", 49152).unwrap();
        assert_eq!(r.port, 49152);
    }

    #[test]
    fn bad() {
        assert_eq!(relay_addr("", 9), Err(AllocError::EmptyIp));
        assert_eq!(relay_addr("1.1.1.1", 0), Err(AllocError::BadPort));
    }
}

