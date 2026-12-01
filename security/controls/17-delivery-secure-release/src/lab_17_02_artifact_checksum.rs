//! Lab 17-02 — Release artifact checksum
//!
//! **WHY:** Verify integrity of release artifacts before promote.
//! **WORKED EXAMPLE:** sha256 match → ok; mismatch → reject.
//! **HARD MODE:** Rebuild verifier.
//! DEFENSIVE ONLY.

use ring::digest;

#[derive(Debug, Clone)]
pub struct Artifact {
    pub name: String,
    pub content: Vec<u8>,
    pub expected_sha256: String,
}

pub fn sha256_hex(data: &[u8]) -> String {
    let d = digest::digest(&digest::SHA256, data);
    d.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

pub fn verify_artifact(art: &Artifact) -> bool {
    sha256_hex(&art.content) == art.expected_sha256.to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify() {
        let data = b"release-bytes";
        let digest = sha256_hex(data);
        assert!(verify_artifact(&Artifact {
            name: "app.tar".into(),
            content: data.to_vec(),
            expected_sha256: digest,
        }));
        assert!(!verify_artifact(&Artifact {
            name: "app.tar".into(),
            content: data.to_vec(),
            expected_sha256: "0".repeat(64),
        }));
    }
}
