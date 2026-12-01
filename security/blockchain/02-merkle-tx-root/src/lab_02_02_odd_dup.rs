//! Lab 02-02 — Merkle tree with odd-leaf duplicate + inclusion proof
//!
//! **WHY:** Bitcoin-style trees duplicate the last hash when a level has odd
//! count. Inclusion proofs must verify against the root; bad siblings fail closed.
//! **WORKED EXAMPLE:** txids [t0,t1,t2] → duplicate t2 at leaf level; proof for t0 verifies.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofErr {
    EmptyTxids,
    IndexOutOfRange { index: usize, len: usize },
    BadProof,
    EmptySibling,
}

fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn h_pair(left: &str, right: &str) -> String {
    let mut buf = Vec::with_capacity(left.len() + right.len() + 1);
    buf.extend_from_slice(left.as_bytes());
    buf.push(0x01);
    buf.extend_from_slice(right.as_bytes());
    format!("{:016x}", fnv1a64(&buf))
}

fn h_leaf(txid: &str) -> String {
    let mut buf = Vec::with_capacity(txid.len() + 1);
    buf.push(0x00);
    buf.extend_from_slice(txid.as_bytes());
    format!("{:016x}", fnv1a64(&buf))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MerkleTree {
    /// Level 0 = leaves, last = [root].
    pub levels: Vec<Vec<String>>,
}

impl MerkleTree {
    pub fn build(txids: &[String]) -> Result<Self, ProofErr> {
        if txids.is_empty() {
            return Err(ProofErr::EmptyTxids);
        }
        let mut level: Vec<String> = txids.iter().map(|t| h_leaf(t)).collect();
        let mut levels = vec![level.clone()];
        while level.len() > 1 {
            if level.len() % 2 == 1 {
                level.push(level.last().unwrap().clone());
            }
            let mut next = Vec::with_capacity(level.len() / 2);
            for chunk in level.chunks(2) {
                next.push(h_pair(&chunk[0], &chunk[1]));
            }
            levels.push(next.clone());
            level = next;
        }
        Ok(Self { levels })
    }

    pub fn root(&self) -> &str {
        &self.levels.last().unwrap()[0]
    }

    pub fn prove(&self, index: usize) -> Result<Vec<(bool, String)>, ProofErr> {
        let leaves = &self.levels[0];
        if index >= leaves.len() {
            return Err(ProofErr::IndexOutOfRange {
                index,
                len: leaves.len(),
            });
        }
        let mut proof = Vec::new();
        let mut idx = index;
        for level in &self.levels[..self.levels.len() - 1] {
            let mut layer = level.clone();
            if layer.len() % 2 == 1 {
                layer.push(layer.last().unwrap().clone());
            }
            let sibling_idx = if idx % 2 == 0 { idx + 1 } else { idx - 1 };
            let sibling = layer[sibling_idx].clone();
            let sibling_is_left = idx % 2 == 1;
            proof.push((sibling_is_left, sibling));
            idx /= 2;
        }
        Ok(proof)
    }
}

/// Verify inclusion: fold leaf with proof siblings and compare to root.
pub fn verify_inclusion(
    txid: &str,
    proof: &[(bool, String)],
    root: &str,
) -> Result<(), ProofErr> {
    let mut hash = h_leaf(txid);
    for (sib_is_left, sib) in proof {
        if sib.is_empty() {
            return Err(ProofErr::EmptySibling);
        }
        hash = if *sib_is_left {
            h_pair(sib, &hash)
        } else {
            h_pair(&hash, sib)
        };
    }
    if hash == root {
        Ok(())
    } else {
        Err(ProofErr::BadProof)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_count_tree_and_valid_proof() {
        let txids = vec!["t0".into(), "t1".into(), "t2".into()];
        let tree = MerkleTree::build(&txids).unwrap();
        assert_eq!(tree.levels[0].len(), 3);
        let proof = tree.prove(0).unwrap();
        verify_inclusion("t0", &proof, tree.root()).unwrap();
        verify_inclusion("t2", &tree.prove(2).unwrap(), tree.root()).unwrap();
    }

    #[test]
    fn rejects_bad_proof_empty_and_oob() {
        let txids = vec!["a".into(), "b".into()];
        let tree = MerkleTree::build(&txids).unwrap();
        let mut proof = tree.prove(0).unwrap();
        if let Some((_, sib)) = proof.first_mut() {
            *sib = "ffff".into();
        }
        assert_eq!(
            verify_inclusion("a", &proof, tree.root()),
            Err(ProofErr::BadProof)
        );
        assert_eq!(MerkleTree::build(&[]), Err(ProofErr::EmptyTxids));
        assert!(matches!(
            tree.prove(9),
            Err(ProofErr::IndexOutOfRange { .. })
        ));
        assert_eq!(
            verify_inclusion("a", &[(false, String::new())], "x"),
            Err(ProofErr::EmptySibling)
        );
    }
}
