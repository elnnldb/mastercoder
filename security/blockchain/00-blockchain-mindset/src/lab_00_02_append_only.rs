//! Lab 00-02 — append-only tip extension
//!
//! **WHY:** A blockchain tip advances by linking a new block's `prev` to the
//! current tip hash. Rewriting an intermediate hash is a history break, not an
//! append — labs must detect that before any "consensus" story.
//! **WORKED EXAMPLE:** tip=`aa`, next.prev=`aa` → Ok(new tip); next.prev=`bb` → BrokenLink.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainErr {
    EmptyTip,
    EmptyBlockHash,
    BrokenLink { expected_prev: String, got: String },
    HistoryRewrite { height: usize },
    DuplicateHash(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockRef {
    pub hash: String,
    pub prev: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppendOnlyChain {
    /// Genesis-first ordered hashes.
    hashes: Vec<String>,
}

impl AppendOnlyChain {
    pub fn new_genesis(genesis_hash: impl Into<String>) -> Result<Self, ChainErr> {
        let h = genesis_hash.into();
        if h.is_empty() {
            return Err(ChainErr::EmptyBlockHash);
        }
        Ok(Self { hashes: vec![h] })
    }

    pub fn tip(&self) -> Result<&str, ChainErr> {
        self.hashes
            .last()
            .map(|s| s.as_str())
            .ok_or(ChainErr::EmptyTip)
    }

    pub fn height(&self) -> usize {
        self.hashes.len()
    }

    pub fn hash_at(&self, height: usize) -> Option<&str> {
        self.hashes.get(height).map(|s| s.as_str())
    }

    /// Append only if `block.prev` equals current tip and hash is fresh.
    pub fn extend(&mut self, block: BlockRef) -> Result<&str, ChainErr> {
        if block.hash.is_empty() {
            return Err(ChainErr::EmptyBlockHash);
        }
        let tip = self.tip()?.to_string();
        if block.prev != tip {
            return Err(ChainErr::BrokenLink {
                expected_prev: tip,
                got: block.prev,
            });
        }
        if self.hashes.iter().any(|h| h == &block.hash) {
            return Err(ChainErr::DuplicateHash(block.hash));
        }
        self.hashes.push(block.hash);
        self.tip()
    }

    /// Reject any attempt to replace a hash at height < tip (non-append).
    pub fn refuse_rewrite(&self, height: usize, new_hash: &str) -> Result<(), ChainErr> {
        if height >= self.hashes.len() {
            return Ok(());
        }
        if self.hashes[height] != new_hash {
            return Err(ChainErr::HistoryRewrite { height });
        }
        Ok(())
    }
}

pub fn tip_extends(prev_tip: &str, next_prev: &str) -> Result<(), ChainErr> {
    if prev_tip.is_empty() {
        return Err(ChainErr::EmptyTip);
    }
    if next_prev == prev_tip {
        Ok(())
    } else {
        Err(ChainErr::BrokenLink {
            expected_prev: prev_tip.to_string(),
            got: next_prev.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_success_and_link_check() {
        let mut c = AppendOnlyChain::new_genesis("gen").unwrap();
        assert_eq!(c.tip().unwrap(), "gen");
        tip_extends("gen", "gen").unwrap();
        let tip = c
            .extend(BlockRef {
                hash: "b1".into(),
                prev: "gen".into(),
            })
            .unwrap();
        assert_eq!(tip, "b1");
        assert_eq!(c.height(), 2);
        c.extend(BlockRef {
            hash: "b2".into(),
            prev: "b1".into(),
        })
        .unwrap();
        assert_eq!(c.hash_at(0), Some("gen"));
    }

    #[test]
    fn broken_link_duplicate_and_rewrite_fail() {
        let mut c = AppendOnlyChain::new_genesis("gen").unwrap();
        assert!(matches!(
            c.extend(BlockRef {
                hash: "x".into(),
                prev: "nope".into(),
            }),
            Err(ChainErr::BrokenLink { .. })
        ));
        c.extend(BlockRef {
            hash: "b1".into(),
            prev: "gen".into(),
        })
        .unwrap();
        assert_eq!(
            c.extend(BlockRef {
                hash: "b1".into(),
                prev: "b1".into(),
            }),
            Err(ChainErr::DuplicateHash("b1".into()))
        );
        assert_eq!(
            c.refuse_rewrite(0, "evil"),
            Err(ChainErr::HistoryRewrite { height: 0 })
        );
        assert!(c.refuse_rewrite(0, "gen").is_ok());
        assert_eq!(tip_extends("", "x"), Err(ChainErr::EmptyTip));
    }
}
