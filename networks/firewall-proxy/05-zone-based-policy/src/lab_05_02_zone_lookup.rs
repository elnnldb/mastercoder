//! Lab 05-02 — Zone-pair policy lookup
//!
//! **WHY:** Map interfaces/addresses to zones, then apply matrix.
//! **WORKED EXAMPLE:** Interface → zone then matrix_verdict.
//! **HARD MODE:** Wipe; rebuild `zone_for` + `evaluate_pair`.
//! DEFENSIVE / AUTHORIZED LAB ONLY.

use crate::lab_05_01_zone_matrix::{matrix_verdict, Zone, ZoneVerdict};

#[derive(Debug, Clone)]
pub struct ZoneMap {
    pub entries: Vec<(String, Zone)>,
}

impl ZoneMap {
    pub fn zone_for(&self, label: &str) -> Option<Zone> {
        self.entries
            .iter()
            .find(|(k, _)| k == label)
            .map(|(_, z)| *z)
    }
}

pub fn evaluate_pair(map: &ZoneMap, from_label: &str, to_label: &str) -> Option<ZoneVerdict> {
    let from = map.zone_for(from_label)?;
    let to = map.zone_for(to_label)?;
    Some(matrix_verdict(from, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> ZoneMap {
        ZoneMap {
            entries: vec![
                ("lan0".into(), Zone::Trust),
                ("wan0".into(), Zone::Untrust),
                ("dmz0".into(), Zone::Dmz),
            ],
        }
    }

    #[test]
    fn wan_to_lan_denied() {
        assert_eq!(
            evaluate_pair(&map(), "wan0", "lan0"),
            Some(ZoneVerdict::Deny)
        );
    }

    #[test]
    fn lan_to_dmz_allowed() {
        assert_eq!(
            evaluate_pair(&map(), "lan0", "dmz0"),
            Some(ZoneVerdict::Allow)
        );
    }

    #[test]
    fn unknown_label() {
        assert!(evaluate_pair(&map(), "lan0", "unknown").is_none());
    }
}
