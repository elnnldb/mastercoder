//! Lab 01-01 — Five-tuple packet meta
//!
//! **WHY:** ACLs key on src/dst IP, ports, and protocol.
//! **WORKED EXAMPLE:** Build and compare `FiveTuple` values.
//! **HARD MODE:** Wipe; rebuild equality + proto helpers.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FiveTuple {
    pub src_ip: String,
    pub dst_ip: String,
    pub src_port: u16,
    pub dst_port: u16,
    /// 6 = TCP, 17 = UDP, 1 = ICMP (sketch).
    pub proto: u8,
}

impl FiveTuple {
    pub fn new(src_ip: &str, dst_ip: &str, src_port: u16, dst_port: u16, proto: u8) -> Self {
        Self {
            src_ip: src_ip.into(),
            dst_ip: dst_ip.into(),
            src_port,
            dst_port,
            proto,
        }
    }

    pub fn is_tcp(&self) -> bool {
        self.proto == 6
    }

    pub fn is_udp(&self) -> bool {
        self.proto == 17
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_tuple() {
        let t = FiveTuple::new("10.0.0.1", "10.0.0.2", 40000, 443, 6);
        assert!(t.is_tcp());
        assert!(!t.is_udp());
        assert_eq!(t.dst_port, 443);
    }

    #[test]
    fn equality() {
        let a = FiveTuple::new("192.0.2.1", "198.51.100.1", 53, 53, 17);
        let b = FiveTuple::new("192.0.2.1", "198.51.100.1", 53, 53, 17);
        assert_eq!(a, b);
        assert!(a.is_udp());
    }
}
