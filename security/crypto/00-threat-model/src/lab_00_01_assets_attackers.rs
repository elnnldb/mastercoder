//! Lab 00-01 — assets & attackers
//!
//! **WHY:** Crypto without a threat model is cargo-cult. Name assets and who can touch them.
//!
//! **WORKED EXAMPLE:** password verifier vs session token vs data-at-rest key.
//!
//! **HARD MODE:** blank and rebuild in 48h.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    PasswordVerifier,
    SessionToken,
    DataKey,
    PublicConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Attacker {
    NetworkEavesdropper,
    ActiveMitm,
    OfflineDbThief,
    MaliciousInsider,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asset {
    pub name: &'static str,
    pub kind: AssetKind,
    pub confidentiality: bool,
    pub integrity: bool,
    pub authenticity: bool,
}

pub fn default_assets() -> Vec<Asset> {
    vec![
        Asset {
            name: "pw_hash",
            kind: AssetKind::PasswordVerifier,
            confidentiality: true,
            integrity: true,
            authenticity: true,
        },
        Asset {
            name: "session",
            kind: AssetKind::SessionToken,
            confidentiality: true,
            integrity: true,
            authenticity: true,
        },
        Asset {
            name: "dek",
            kind: AssetKind::DataKey,
            confidentiality: true,
            integrity: true,
            authenticity: true,
        },
        Asset {
            name: "feature_flags",
            kind: AssetKind::PublicConfig,
            confidentiality: false,
            integrity: true,
            authenticity: true,
        },
    ]
}

pub fn relevant_attackers(asset: &Asset) -> Vec<Attacker> {
    use Attacker::*;
    let mut out = Vec::new();
    if asset.confidentiality {
        out.extend([NetworkEavesdropper, OfflineDbThief, MaliciousInsider]);
    }
    if asset.authenticity || asset.integrity {
        out.extend([ActiveMitm, MaliciousInsider]);
    }
    if asset.kind == AssetKind::PasswordVerifier {
        out.push(OfflineDbThief);
    }
    out.sort_by_key(|a| *a as u8);
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_cover_core_assets() {
        let names: Vec<_> = default_assets().iter().map(|a| a.name).collect();
        assert!(names.contains(&"pw_hash"));
        assert!(names.contains(&"dek"));
    }

    #[test]
    fn confidential_asset_lists_eavesdropper() {
        let dek = default_assets().into_iter().find(|a| a.name == "dek").unwrap();
        assert!(relevant_attackers(&dek).contains(&Attacker::NetworkEavesdropper));
    }

    #[test]
    fn public_config_skips_confidentiality_attackers_only() {
        let flags = default_assets()
            .into_iter()
            .find(|a| a.name == "feature_flags")
            .unwrap();
        let atk = relevant_attackers(&flags);
        assert!(!atk.contains(&Attacker::NetworkEavesdropper));
        assert!(atk.contains(&Attacker::ActiveMitm));
    }
}
