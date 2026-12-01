//! Lab 05-02 — Signed manifest check (educational)
//!
//! **WHY:** OTA without authenticity is remote code execution. Check a tag before apply.
//! **WORKED EXAMPLE:** educational MAC tag must match shared secret digest.
//! **HARD MODE:** Wipe; note real systems use asymmetric sigs; never invent crypto for production.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn digest(data: &[u8]) -> String {
    let mut h = DefaultHasher::new();
    data.hash(&mut h);
    format!("{:016x}", h.finish())
}

pub fn manifest_tag(body: &[u8], secret: &[u8]) -> String {
    let mut buf = secret.to_vec();
    buf.extend_from_slice(body);
    digest(&buf)
}

pub fn verify_manifest(body: &[u8], secret: &[u8], tag: &str) -> bool {
    manifest_tag(body, secret) == tag
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest() {
        let body = b"fw:1.2";
        let secret = b"s3cret";
        let tag = manifest_tag(body, secret);
        assert!(verify_manifest(body, secret, &tag));
        assert!(!verify_manifest(body, secret, "deadbeef"));
    }
}

