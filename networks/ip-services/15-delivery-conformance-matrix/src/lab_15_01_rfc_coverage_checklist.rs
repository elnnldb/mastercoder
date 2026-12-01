//! Lab 15-01 — RFC coverage checklist
//!
//! **WHY:** Delivery requires explicit RFC topic coverage, not vibes.
//! **WORKED EXAMPLE:** Checklist rows for core RFCs in this track.
//! **HARD MODE:** Wipe; rebuild checklist model.
//! DEFENSIVE — documentation gate.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverageRow {
    pub rfc: &'static str,
    pub topic: &'static str,
    pub covered: bool,
}

pub fn track_checklist() -> Vec<CoverageRow> {
    vec![
        CoverageRow { rfc: "RFC 792", topic: "ICMP type/code/checksum", covered: true },
        CoverageRow { rfc: "RFC 1035", topic: "DNS header/QNAME/RDATA", covered: true },
        CoverageRow { rfc: "RFC 4034", topic: "RRSIG fields (no forge)", covered: true },
        CoverageRow { rfc: "RFC 2131", topic: "DHCP op/xid/options", covered: true },
        CoverageRow { rfc: "RFC 8415", topic: "DHCPv6 msg/options", covered: true },
        CoverageRow { rfc: "RFC 5905", topic: "NTP LI/VN/mode/timestamps", covered: true },
        CoverageRow { rfc: "RFC 4271", topic: "BGP header/OPEN/NLRI", covered: true },
        CoverageRow { rfc: "RFC 3416", topic: "SNMP BER OID/GET sketch", covered: true },
        CoverageRow { rfc: "RFC 7042/802.1AB", topic: "LLDP TLV", covered: true },
        CoverageRow { rfc: "RFC 2328", topic: "OSPF Hello light", covered: true },
    ]
}

pub fn coverage_ratio(rows: &[CoverageRow]) -> f64 {
    if rows.is_empty() {
        return 0.0;
    }
    let ok = rows.iter().filter(|r| r.covered).count();
    ok as f64 / rows.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_core_marked() {
        let rows = track_checklist();
        assert!(rows.len() >= 10);
        assert_eq!(coverage_ratio(&rows), 1.0);
    }

    #[test]
    fn missing_lowers_ratio() {
        let mut rows = track_checklist();
        rows[0].covered = false;
        assert!(coverage_ratio(&rows) < 1.0);
    }
}
