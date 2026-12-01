//! Lab 00-01 — STRIDE asset inventory
//!
//! **WHY:** Threat modeling starts with assets + STRIDE categories, not tools.
//! **WORKED EXAMPLE:** session_token → Spoofing + Information Disclosure.
//! **HARD MODE:** Wipe; rebuild STRIDE mapper from threats only.
//! DEFENSIVE ONLY.

use std::collections::BTreeSet;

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
pub struct Asset {
    pub name: &'static str,
    pub confidentiality: bool,
    pub integrity: bool,
    pub availability: bool,
}

pub fn threats_for(asset: &Asset) -> BTreeSet<Stride> {
    let mut out = BTreeSet::new();
    if asset.confidentiality {
        out.insert(Stride::InformationDisclosure);
        out.insert(Stride::Spoofing);
    }
    if asset.integrity {
        out.insert(Stride::Tampering);
        out.insert(Stride::Repudiation);
    }
    if asset.availability {
        out.insert(Stride::DenialOfService);
    }
    out.insert(Stride::ElevationOfPrivilege);
    out
}

pub fn inventory() -> Vec<Asset> {
    vec![
        Asset { name: "session_token", confidentiality: true, integrity: true, availability: true },
        Asset { name: "public_marketing_copy", confidentiality: false, integrity: true, availability: true },
        Asset { name: "password_verifier", confidentiality: true, integrity: true, availability: true },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_token_threats() {
        let tok = inventory().into_iter().find(|a| a.name == "session_token").unwrap();
        let t = threats_for(&tok);
        assert!(t.contains(&Stride::InformationDisclosure));
        assert!(t.contains(&Stride::Spoofing));
        assert!(t.contains(&Stride::DenialOfService));
    }

    #[test]
    fn public_copy_still_integrity() {
        let pub_ = inventory().into_iter().find(|a| a.name == "public_marketing_copy").unwrap();
        let t = threats_for(&pub_);
        assert!(t.contains(&Stride::Tampering));
        assert!(!t.contains(&Stride::InformationDisclosure));
    }
}
