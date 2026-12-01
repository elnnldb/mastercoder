//! Lab 04-02 — Type covered + algorithm fields
//!
//! **WHY:** type_covered names the RR set; algorithm is a registry code — data only.
//! **WORKED EXAMPLE:** Classify covered types; map known alg codes without crypto.
//! **HARD MODE:** Wipe; rebuild classifiers.
//! DEFENSIVE — **no** forge / verify.

pub fn type_covered_name(t: u16) -> Option<&'static str> {
    match t {
        1 => Some("A"),
        2 => Some("NS"),
        15 => Some("MX"),
        16 => Some("TXT"),
        28 => Some("AAAA"),
        48 => Some("DNSKEY"),
        _ => None,
    }
}

pub fn algorithm_name(a: u8) -> Option<&'static str> {
    // Registry names as vocabulary — labs do NOT implement crypto.
    match a {
        5 => Some("RSASHA1"),
        8 => Some("RSASHA256"),
        10 => Some("RSASHA512"),
        13 => Some("ECDSAP256SHA256"),
        14 => Some("ECDSAP384SHA384"),
        15 => Some("ED25519"),
        _ => None,
    }
}

pub fn labels_plausible(labels: u8, qname_labels: u8) -> bool {
    // Sketch: labels field should not exceed name label count (wildcard rules aside).
    labels <= qname_labels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covered_a_aaaa() {
        assert_eq!(type_covered_name(1), Some("A"));
        assert_eq!(type_covered_name(28), Some("AAAA"));
        assert!(type_covered_name(999).is_none());
    }

    #[test]
    fn alg_vocab_only() {
        assert_eq!(algorithm_name(8), Some("RSASHA256"));
        assert_eq!(algorithm_name(15), Some("ED25519"));
        assert!(algorithm_name(255).is_none());
    }

    #[test]
    fn labels_gate() {
        assert!(labels_plausible(2, 3));
        assert!(!labels_plausible(5, 2));
    }
}
