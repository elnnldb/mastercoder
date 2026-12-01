//! Lab 01-01 — Layer digest
//!
//! **WHY:** OCI images are content-addressed; layer order + digests define identity.
//! **WORKED EXAMPLE:** Chain layer digests into a rootfs fingerprint (sketch hash).
//! **HARD MODE:** Wipe; rebuild digest chaining.

/// Toy digest: stable non-crypto fingerprint for host tests (not SHA-256).
pub fn toy_digest(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("sha256:{:016x}", h)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer {
    pub media_type: String,
    pub digest: String,
    pub size: u64,
}

pub fn layer_from_payload(payload: &[u8]) -> Layer {
    Layer {
        media_type: "application/vnd.oci.image.layer.v1.tar".into(),
        digest: toy_digest(payload),
        size: payload.len() as u64,
    }
}

/// Chain digests in order: H(prev || layer_digest).
pub fn chain_rootfs(layers: &[Layer]) -> Result<String, &'static str> {
    if layers.is_empty() {
        return Err("no layers");
    }
    let mut acc = String::new();
    for layer in layers {
        if !layer.digest.starts_with("sha256:") {
            return Err("bad layer digest");
        }
        let mut buf = acc.into_bytes();
        buf.extend_from_slice(layer.digest.as_bytes());
        acc = toy_digest(&buf);
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_stable_and_sensitive() {
        let a = toy_digest(b"hello");
        let b = toy_digest(b"hello");
        let c = toy_digest(b"world");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert!(a.starts_with("sha256:"));
    }

    #[test]
    fn chain_depends_on_order() {
        let l0 = layer_from_payload(b"base");
        let l1 = layer_from_payload(b"app");
        let fwd = chain_rootfs(&[l0.clone(), l1.clone()]).unwrap();
        let rev = chain_rootfs(&[l1, l0]).unwrap();
        assert_ne!(fwd, rev);
    }

    #[test]
    fn empty_chain_fails() {
        assert_eq!(chain_rootfs(&[]), Err("no layers"));
    }
}
