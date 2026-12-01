//! Lab 04-01 — SNAT source rewrite table
//!
//! **WHY:** Outbound traffic may rewrite source to public/egress IP.
//! **WORKED EXAMPLE:** Map private src → SNAT address (RFC 1918 sketch).
//! **HARD MODE:** Wipe; rebuild `apply_snat`.
//! DEFENSIVE / AUTHORIZED LAB ONLY — rewrite table sketch, not live NAT.

#[derive(Debug, Clone)]
pub struct SnatRule {
    pub match_src_prefix: String,
    pub snat_ip: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacketAddrs {
    pub src: String,
    pub dst: String,
}

pub fn apply_snat(rules: &[SnatRule], pkt: &PacketAddrs) -> PacketAddrs {
    for r in rules {
        if pkt.src == r.match_src_prefix {
            return PacketAddrs {
                src: r.snat_ip.clone(),
                dst: pkt.dst.clone(),
            };
        }
    }
    pkt.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_private_src() {
        let rules = [SnatRule {
            match_src_prefix: "10.0.0.5".into(),
            snat_ip: "203.0.113.10".into(),
        }];
        let pkt = PacketAddrs {
            src: "10.0.0.5".into(),
            dst: "198.51.100.1".into(),
        };
        let out = apply_snat(&rules, &pkt);
        assert_eq!(out.src, "203.0.113.10");
        assert_eq!(out.dst, "198.51.100.1");
    }

    #[test]
    fn passthrough_when_no_rule() {
        let rules: [SnatRule; 0] = [];
        let pkt = PacketAddrs {
            src: "10.0.0.9".into(),
            dst: "198.51.100.1".into(),
        };
        assert_eq!(apply_snat(&rules, &pkt), pkt);
    }
}
