//! Lab 02-01 — Merkle parent hash from left/right children
//!
//! **WHY:** Internal Merkle nodes are `H(left || right)`. Parent construction is
//! the primitive for tree build and inclusion proofs.
//! **WORKED EXAMPLE:** parent("aa","bb") is stable hex; parent(a,b) != parent(b,a).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MerkleErr {
    EmptyLeaf,
    LeafTooLong(usize),
    EmptyLevel,
}

const MAX_DIGEST_CHARS: usize = 128;

fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn hash_bytes(data: &[u8]) -> String {
    format!("{:016x}", fnv1a64(data))
}

fn validate_digest(d: &str) -> Result<(), MerkleErr> {
    if d.is_empty() {
        return Err(MerkleErr::EmptyLeaf);
    }
    if d.len() > MAX_DIGEST_CHARS {
        return Err(MerkleErr::LeafTooLong(d.len()));
    }
    Ok(())
}

/// Pair-hash: H(left || 0x01 || right) with domain separator byte.
pub fn merkle_parent(left: &str, right: &str) -> Result<String, MerkleErr> {
    validate_digest(left)?;
    validate_digest(right)?;
    let mut buf = Vec::with_capacity(left.len() + right.len() + 1);
    buf.extend_from_slice(left.as_bytes());
    buf.push(0x01);
    buf.extend_from_slice(right.as_bytes());
    Ok(hash_bytes(&buf))
}

/// Hash a single txid leaf with leaf-tag domain separator.
pub fn leaf_hash(txid: &str) -> Result<String, MerkleErr> {
    validate_digest(txid)?;
    let mut buf = Vec::with_capacity(txid.len() + 1);
    buf.push(0x00);
    buf.extend_from_slice(txid.as_bytes());
    Ok(hash_bytes(&buf))
}

pub fn parent_level(level: &[String]) -> Result<Vec<String>, MerkleErr> {
    if level.is_empty() {
        return Err(MerkleErr::EmptyLevel);
    }
    let mut next = Vec::with_capacity(level.len().div_ceil(2));
    let mut i = 0;
    while i < level.len() {
        let left = &level[i];
        let right = if i + 1 < level.len() {
            &level[i + 1]
        } else {
            left
        };
        next.push(merkle_parent(left, right)?);
        i += 2;
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_deterministic_and_order_sensitive() {
        let p = merkle_parent("aa", "bb").unwrap();
        assert_eq!(p, merkle_parent("aa", "bb").unwrap());
        assert_ne!(p, merkle_parent("bb", "aa").unwrap());
        let leaf = leaf_hash("tx1").unwrap();
        assert_ne!(leaf, "tx1");
    }

    #[test]
    fn parent_level_pairs_and_rejects_empty() {
        let lvl = vec!["a".into(), "b".into(), "c".into(), "d".into()];
        let next = parent_level(&lvl).unwrap();
        assert_eq!(next.len(), 2);
        assert_eq!(next[0], merkle_parent("a", "b").unwrap());
        assert_eq!(parent_level(&[]), Err(MerkleErr::EmptyLevel));
        assert_eq!(merkle_parent("", "b"), Err(MerkleErr::EmptyLeaf));
        let big = "x".repeat(MAX_DIGEST_CHARS + 1);
        assert!(matches!(
            merkle_parent(&big, "y"),
            Err(MerkleErr::LeafTooLong(_))
        ));
    }
}
