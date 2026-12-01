//! Lab 14-02 — Provenance record
//!
//! **WHY:** Attestation binds digest + builder + source revision for auditors.
//! **WORKED EXAMPLE:** ProvenanceRecord JSON-ish fields must be complete to seal.
//! **HARD MODE:** Rebuild seal() completeness rules.
//! DEFENSIVE ONLY — release phase.

use crate::lab_14_01_artifact_checksum::sha256_hex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvenanceRecord {
    pub artifact_name: String,
    pub digest_sha256: String,
    pub source_revision: String,
    pub builder_id: String,
    pub build_timestamp: String,
}

pub fn make_record(
    name: &str,
    bytes: &[u8],
    revision: &str,
    builder: &str,
    ts: &str,
) -> ProvenanceRecord {
    ProvenanceRecord {
        artifact_name: name.into(),
        digest_sha256: sha256_hex(bytes),
        source_revision: revision.into(),
        builder_id: builder.into(),
        build_timestamp: ts.into(),
    }
}

pub fn seal_complete(r: &ProvenanceRecord) -> bool {
    !r.artifact_name.is_empty()
        && r.digest_sha256.len() == 64
        && !r.source_revision.is_empty()
        && !r.builder_id.is_empty()
        && !r.build_timestamp.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seals() {
        let r = make_record(
            "app.tar.gz",
            b"bytes",
            "git:abcdef",
            "ci-builder-1",
            "2026-12-01T00:00:00Z",
        );
        assert!(seal_complete(&r));
        assert_eq!(r.digest_sha256, sha256_hex(b"bytes"));
    }

    #[test]
    fn incomplete_fails() {
        let mut r = make_record("x", b"y", "rev", "b", "t");
        r.source_revision.clear();
        assert!(!seal_complete(&r));
    }
}
