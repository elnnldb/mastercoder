//! Capstone harness — hash-linked header chain verification
//!
//! Builds a toy blockchain of headers `{prev, merkle, nonce}`, verifies the
//! link, and detects breaks. TOY HASH only (xor-rotate), not production crypto.
//! DEFENSIVE / AUTHORIZED LAB ONLY — no RPC, no mainnet keys.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkErr {
    EmptyField,
    BrokenLink { height: usize, expected: String, got: String },
    EmptyChain,
    BadMerkle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockHeader {
    pub prev: String,
    pub merkle: String,
    pub nonce: u64,
}

/// Toy non-cryptographic digest for lab linkage (NOT SHA-256).
pub fn toy_hash(parts: &[&str]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for p in parts {
        for b in p.as_bytes() {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= 0xff;
        h = h.rotate_left(13);
    }
    format!("{h:016x}")
}

pub fn header_id(h: &BlockHeader) -> String {
    toy_hash(&[&h.prev, &h.merkle, &h.nonce.to_string()])
}

#[derive(Debug, Default, Clone)]
pub struct LinkedChain {
    headers: Vec<(String, BlockHeader)>,
}

impl LinkedChain {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.headers.len()
    }

    pub fn tip_id(&self) -> Option<&str> {
        self.headers.last().map(|(id, _)| id.as_str())
    }

    pub fn genesis(merkle: &str, nonce: u64) -> Result<Self, LinkErr> {
        if merkle.trim().is_empty() {
            return Err(LinkErr::EmptyField);
        }
        let hdr = BlockHeader {
            prev: "0".repeat(16),
            merkle: merkle.into(),
            nonce,
        };
        let id = header_id(&hdr);
        Ok(Self {
            headers: vec![(id, hdr)],
        })
    }

    pub fn append(&mut self, merkle: &str, nonce: u64) -> Result<String, LinkErr> {
        if merkle.trim().is_empty() {
            return Err(LinkErr::EmptyField);
        }
        let prev = self.tip_id().ok_or(LinkErr::EmptyChain)?.to_string();
        let hdr = BlockHeader {
            prev,
            merkle: merkle.into(),
            nonce,
        };
        let id = header_id(&hdr);
        self.headers.push((id.clone(), hdr));
        Ok(id)
    }

    pub fn verify(&self) -> Result<(), LinkErr> {
        if self.headers.is_empty() {
            return Err(LinkErr::EmptyChain);
        }
        for (i, (id, hdr)) in self.headers.iter().enumerate() {
            if hdr.merkle.trim().is_empty() {
                return Err(LinkErr::BadMerkle);
            }
            let expect = header_id(hdr);
            if &expect != id {
                return Err(LinkErr::BrokenLink {
                    height: i,
                    expected: expect,
                    got: id.clone(),
                });
            }
            if i > 0 {
                let parent_id = &self.headers[i - 1].0;
                if &hdr.prev != parent_id {
                    return Err(LinkErr::BrokenLink {
                        height: i,
                        expected: parent_id.clone(),
                        got: hdr.prev.clone(),
                    });
                }
            }
        }
        Ok(())
    }
}

/// Legacy façade used by early brief.
pub fn linked(prev: &str, header_prev: &str) -> bool {
    !prev.is_empty() && prev == header_prev
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_verifies_chain() {
        let mut c = LinkedChain::genesis("m0", 1).unwrap();
        c.append("m1", 2).unwrap();
        c.append("m2", 3).unwrap();
        assert_eq!(c.len(), 3);
        c.verify().unwrap();
        assert!(linked(c.tip_id().unwrap(), c.tip_id().unwrap()));
    }

    #[test]
    fn detects_tampered_link() {
        let mut c = LinkedChain::genesis("m0", 1).unwrap();
        c.append("m1", 2).unwrap();
        // Corrupt prev of tip
        c.headers[1].1.prev = "deadbeef".into();
        assert!(matches!(c.verify(), Err(LinkErr::BrokenLink { height: 1, .. })));
        assert!(!linked("a", "b"));
    }

    #[test]
    fn rejects_empty_merkle() {
        assert_eq!(LinkedChain::genesis("", 1).err(), Some(LinkErr::EmptyField));
        let mut c = LinkedChain::genesis("ok", 1).unwrap();
        assert_eq!(c.append("  ", 2).err(), Some(LinkErr::EmptyField));
    }
}
