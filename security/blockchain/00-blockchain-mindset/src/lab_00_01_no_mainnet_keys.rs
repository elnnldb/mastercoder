//! Lab 00-01 — refuse mainnet private keys in fixtures
//!
//! **WHY:** Training fixtures must never carry mainnet signing material. A leaked
//! key in a repo is irreversible loss; labs use host façades and test/regtest only.
//! **WORKED EXAMPLE:** `Network::Test` + empty keys → Ok; `mainnet` label or
//! 64-hex key blob → Err(MainnetKeyForbidden / NetworkNotAllowed).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    Test,
    Regtest,
    Mainnet,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureErr {
    NetworkNotAllowed(String),
    MainnetKeyForbidden,
    KeyLooksLikeHexSecret,
    EmptyNetworkLabel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyFixture {
    pub network_label: String,
    /// Opaque key material for simulators — never real mainnet secrets.
    pub key_material: Vec<u8>,
    pub is_mainnet_marked: bool,
}

impl Network {
    pub fn parse(label: &str) -> Self {
        match label.trim().to_ascii_lowercase().as_str() {
            "test" | "testnet" | "test-sim" | "host-facade" => Network::Test,
            "regtest" | "reg-test" => Network::Regtest,
            "mainnet" | "main" | "livenet" => Network::Mainnet,
            _ => Network::Unknown,
        }
    }

    pub fn allowed_for_lab(self) -> bool {
        matches!(self, Network::Test | Network::Regtest)
    }
}

fn looks_like_hex_secret(bytes: &[u8]) -> bool {
    if bytes.len() != 32 && bytes.len() != 64 {
        // Also detect ASCII hex of length 64 (32-byte key encoded).
        if bytes.len() == 64 && bytes.iter().all(|b| b.is_ascii_hexdigit()) {
            return true;
        }
        return false;
    }
    if bytes.len() == 64 && bytes.iter().all(|b| b.is_ascii_hexdigit()) {
        return true;
    }
    // Raw 32-byte blobs in fixtures are treated as potential secp256k1 secrets.
    bytes.len() == 32
}

/// Validate a fixture before any lab code touches it. Fail closed.
pub fn validate_key_fixture(fx: &KeyFixture) -> Result<Network, FixtureErr> {
    if fx.network_label.trim().is_empty() {
        return Err(FixtureErr::EmptyNetworkLabel);
    }
    if fx.is_mainnet_marked {
        return Err(FixtureErr::MainnetKeyForbidden);
    }
    let net = Network::parse(&fx.network_label);
    if !net.allowed_for_lab() {
        return Err(FixtureErr::NetworkNotAllowed(fx.network_label.clone()));
    }
    if !fx.key_material.is_empty() && looks_like_hex_secret(&fx.key_material) {
        return Err(FixtureErr::KeyLooksLikeHexSecret);
    }
    Ok(net)
}

pub fn network_allowlisted(label: &str) -> Result<Network, FixtureErr> {
    let net = Network::parse(label);
    if net.allowed_for_lab() {
        Ok(net)
    } else if label.trim().is_empty() {
        Err(FixtureErr::EmptyNetworkLabel)
    } else {
        Err(FixtureErr::NetworkNotAllowed(label.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_and_regtest_allowed() {
        assert_eq!(network_allowlisted("test").unwrap(), Network::Test);
        assert_eq!(network_allowlisted("regtest").unwrap(), Network::Regtest);
        assert_eq!(network_allowlisted("host-facade").unwrap(), Network::Test);
        let fx = KeyFixture {
            network_label: "testnet".into(),
            key_material: b"sim-token".to_vec(),
            is_mainnet_marked: false,
        };
        assert_eq!(validate_key_fixture(&fx).unwrap(), Network::Test);
    }

    #[test]
    fn mainnet_and_hex_secrets_rejected() {
        assert!(matches!(
            network_allowlisted("mainnet"),
            Err(FixtureErr::NetworkNotAllowed(_))
        ));
        let marked = KeyFixture {
            network_label: "test".into(),
            key_material: b"x".to_vec(),
            is_mainnet_marked: true,
        };
        assert_eq!(
            validate_key_fixture(&marked),
            Err(FixtureErr::MainnetKeyForbidden)
        );
        let hex_key = KeyFixture {
            network_label: "test".into(),
            key_material: b"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                .to_vec(),
            is_mainnet_marked: false,
        };
        assert_eq!(
            validate_key_fixture(&hex_key),
            Err(FixtureErr::KeyLooksLikeHexSecret)
        );
        assert_eq!(
            network_allowlisted(""),
            Err(FixtureErr::EmptyNetworkLabel)
        );
    }
}
