//! Lab 04-02 — DNAT destination rewrite table
//!
//! **WHY:** Inbound VIP/port maps to internal host:port.
//! **WORKED EXAMPLE:** DNAT rewrite on dst IP + port.
//! **HARD MODE:** Wipe; rebuild `apply_dnat`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

#[derive(Debug, Clone)]
pub struct DnatRule {
    pub match_dst: String,
    pub match_dport: u16,
    pub new_dst: String,
    pub new_dport: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacketEndpoint {
    pub dst: String,
    pub dport: u16,
}

pub fn apply_dnat(rules: &[DnatRule], pkt: &PacketEndpoint) -> PacketEndpoint {
    for r in rules {
        if pkt.dst == r.match_dst && pkt.dport == r.match_dport {
            return PacketEndpoint {
                dst: r.new_dst.clone(),
                dport: r.new_dport,
            };
        }
    }
    pkt.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vip_to_backend() {
        let rules = [DnatRule {
            match_dst: "203.0.113.50".into(),
            match_dport: 443,
            new_dst: "10.0.0.20".into(),
            new_dport: 8443,
        }];
        let pkt = PacketEndpoint {
            dst: "203.0.113.50".into(),
            dport: 443,
        };
        let out = apply_dnat(&rules, &pkt);
        assert_eq!(out.dst, "10.0.0.20");
        assert_eq!(out.dport, 8443);
    }

    #[test]
    fn no_match_unchanged() {
        let rules = [DnatRule {
            match_dst: "203.0.113.50".into(),
            match_dport: 443,
            new_dst: "10.0.0.20".into(),
            new_dport: 8443,
        }];
        let pkt = PacketEndpoint {
            dst: "203.0.113.50".into(),
            dport: 80,
        };
        assert_eq!(apply_dnat(&rules, &pkt), pkt);
    }
}
