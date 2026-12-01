//! Lab 16-02 — peer SPIFFE allowlist
//! WHY: mTLS without identity allowlist is just encrypted chaos.
//! WORKED EXAMPLE: peer in allow → ok.
//! HARD MODE: Wipe; add trust-domain match.

use crate::lab_16_01_spiffe_id_parse::SpiffeId;

pub fn peer_allowed(peer: &SpiffeId, allow: &[SpiffeId]) -> bool {
    allow.iter().any(|a| a == peer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_16_01_spiffe_id_parse::parse_spiffe;
    #[test]
    fn allow_hit() {
        let peer = parse_spiffe("spiffe://ex.org/sa/api").unwrap();
        let allow = vec![parse_spiffe("spiffe://ex.org/sa/api").unwrap()];
        assert!(peer_allowed(&peer, &allow));
    }
    #[test]
    fn allow_miss() {
        let peer = parse_spiffe("spiffe://ex.org/sa/evil").unwrap();
        let allow = vec![parse_spiffe("spiffe://ex.org/sa/api").unwrap()];
        assert!(!peer_allowed(&peer, &allow));
    }
}
