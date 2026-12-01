//! Lab 01-02 — Match packet against ACL criteria
//!
//! **WHY:** Wildcard fields let one rule cover many flows.
//! **WORKED EXAMPLE:** Optional IP/port/proto criteria matching.
//! **HARD MODE:** Wipe; rebuild `AclCriteria::matches`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_01_01_five_tuple::FiveTuple;

#[derive(Debug, Clone)]
pub struct AclCriteria {
    pub src_ip: Option<String>,
    pub dst_ip: Option<String>,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub proto: Option<u8>,
}

impl AclCriteria {
    pub fn matches(&self, pkt: &FiveTuple) -> bool {
        if let Some(ref ip) = self.src_ip {
            if ip != &pkt.src_ip {
                return false;
            }
        }
        if let Some(ref ip) = self.dst_ip {
            if ip != &pkt.dst_ip {
                return false;
            }
        }
        if let Some(p) = self.src_port {
            if p != pkt.src_port {
                return false;
            }
        }
        if let Some(p) = self.dst_port {
            if p != pkt.dst_port {
                return false;
            }
        }
        if let Some(pr) = self.proto {
            if pr != pkt.proto {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> FiveTuple {
        FiveTuple::new("10.1.1.10", "10.2.2.20", 51515, 443, 6)
    }

    #[test]
    fn wildcards_match_all() {
        let c = AclCriteria {
            src_ip: None,
            dst_ip: None,
            src_port: None,
            dst_port: None,
            proto: None,
        };
        assert!(c.matches(&sample()));
    }

    #[test]
    fn dst_port_and_proto() {
        let c = AclCriteria {
            src_ip: None,
            dst_ip: Some("10.2.2.20".into()),
            src_port: None,
            dst_port: Some(443),
            proto: Some(6),
        };
        assert!(c.matches(&sample()));
        let bad = AclCriteria {
            src_ip: None,
            dst_ip: None,
            src_port: None,
            dst_port: Some(80),
            proto: Some(6),
        };
        assert!(!bad.matches(&sample()));
    }
}
