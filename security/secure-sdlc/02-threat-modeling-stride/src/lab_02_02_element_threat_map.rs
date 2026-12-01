//! Lab 02-02 — Element → threat map
//!
//! **WHY:** Map each DFD element to concrete threat statements for review.
//! **WORKED EXAMPLE:** "auth_service" process → ElevationOfPrivilege if role check skipped.
//! **HARD MODE:** Produce map for a three-node DFD blind.
//! DEFENSIVE ONLY.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stride {
    Spoofing,
    Tampering,
    Repudiation,
    InformationDisclosure,
    DenialOfService,
    ElevationOfPrivilege,
}

#[derive(Debug, Clone)]
pub struct Threat {
    pub category: Stride,
    pub statement: &'static str,
}

pub fn threats_for_element(name: &str) -> Vec<Threat> {
    match name {
        "login_form" => vec![
            Threat {
                category: Stride::Spoofing,
                statement: "attacker_spoofs_user_via_credential_stuffing",
            },
            Threat {
                category: Stride::DenialOfService,
                statement: "flood_login_exhausts_auth_workers",
            },
        ],
        "auth_service" => vec![
            Threat {
                category: Stride::ElevationOfPrivilege,
                statement: "missing_role_check_grants_admin",
            },
            Threat {
                category: Stride::Tampering,
                statement: "tamper_session_claims_in_memory",
            },
        ],
        "session_store" => vec![
            Threat {
                category: Stride::InformationDisclosure,
                statement: "session_tokens_readable_without_encryption",
            },
            Threat {
                category: Stride::Tampering,
                statement: "attacker_extends_session_ttl",
            },
        ],
        _ => vec![Threat {
            category: Stride::Tampering,
            statement: "unreviewed_element",
        }],
    }
}

pub fn threat_map(elements: &[&str]) -> BTreeMap<String, Vec<Threat>> {
    elements
        .iter()
        .map(|e| ((*e).to_string(), threats_for_element(e)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_has_eop() {
        let t = threats_for_element("auth_service");
        assert!(t.iter().any(|x| x.category == Stride::ElevationOfPrivilege));
    }

    #[test]
    fn map_keys() {
        let m = threat_map(&["login_form", "auth_service", "session_store"]);
        assert_eq!(m.len(), 3);
        assert!(m["session_store"]
            .iter()
            .any(|t| t.category == Stride::InformationDisclosure));
    }
}
