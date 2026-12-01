//! Lab 09-01 — Forbid ECB/MD5 config flags
//!
//! **WHY:** Crypto correct-use gates reject known-broken modes/hashes in config.
//! **WORKED EXAMPLE:** cipher=AES-ECB and hash=MD5 fail the gate.
//! **HARD MODE:** Rebuild forbidden set + scanner from policy.
//! DEFENSIVE ONLY — correct-use gate, not crypto implementation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CryptoConfig {
    pub cipher_mode: String,
    pub hash: String,
    pub kdf: String,
}

pub fn forbidden_modes() -> &'static [&'static str] {
    &["ECB", "AES-ECB", "DES-ECB"]
}

pub fn forbidden_hashes() -> &'static [&'static str] {
    &["MD5", "SHA1", "SHA-1"]
}

pub fn findings(cfg: &CryptoConfig) -> Vec<&'static str> {
    let mut out = Vec::new();
    let mode = cfg.cipher_mode.to_ascii_uppercase();
    let hash = cfg.hash.to_ascii_uppercase();
    if forbidden_modes()
        .iter()
        .any(|f| mode == *f || mode.contains("ECB"))
    {
        out.push("forbidden_cipher_mode");
    }
    if forbidden_hashes().iter().any(|f| hash == *f) {
        out.push("forbidden_hash");
    }
    out
}

pub fn gate_pass(cfg: &CryptoConfig) -> bool {
    findings(cfg).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_config() {
        let cfg = CryptoConfig {
            cipher_mode: "AES-256-GCM".into(),
            hash: "SHA-256".into(),
            kdf: "HKDF-SHA256".into(),
        };
        assert!(gate_pass(&cfg));
    }

    #[test]
    fn blocks_ecb_md5() {
        let cfg = CryptoConfig {
            cipher_mode: "AES-ECB".into(),
            hash: "MD5".into(),
            kdf: "PBKDF2".into(),
        };
        let f = findings(&cfg);
        assert!(f.contains(&"forbidden_cipher_mode"));
        assert!(f.contains(&"forbidden_hash"));
        assert!(!gate_pass(&cfg));
    }
}
