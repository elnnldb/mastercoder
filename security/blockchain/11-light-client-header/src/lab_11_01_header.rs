//! Lab 11-01 — light-client header chain with cumulative work
//!
//! **WHY:** SPV/light clients follow the heaviest valid header chain, not the
//! longest. Lower-work forks must be rejected even if taller.
//! **WORKED EXAMPLE:** genesis work=10; append header work=5 → cum=15; a
//! competing tip with cum=12 is rejected as LowerWork.
//! **HARD MODE:** Wipe; rebuild `HeaderChain::append`.
//! DEFENSIVE LAB — offline header verification sketch; no RPC.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeaderErr {
    EmptyHash,
    EmptyPrev,
    ZeroWork,
    BrokenLink { expected_prev: String, got: String },
    LowerWork { have: u64, candidate: u64 },
    DuplicateHeight,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub hash: String,
    pub prev: String,
    pub work: u64,
    pub height: u64,
}

#[derive(Debug, Clone)]
pub struct HeaderChain {
    headers: Vec<Header>,
    cumulative_work: u64,
}

impl HeaderChain {
    pub fn genesis(hash: &str, work: u64) -> Result<Self, HeaderErr> {
        if hash.trim().is_empty() {
            return Err(HeaderErr::EmptyHash);
        }
        if work == 0 {
            return Err(HeaderErr::ZeroWork);
        }
        Ok(Self {
            headers: vec![Header {
                hash: hash.into(),
                prev: String::new(),
                work,
                height: 0,
            }],
            cumulative_work: work,
        })
    }

    pub fn tip(&self) -> &Header {
        self.headers.last().expect("non-empty")
    }

    pub fn cumulative_work(&self) -> u64 {
        self.cumulative_work
    }

    pub fn len(&self) -> usize {
        self.headers.len()
    }

    pub fn append(&mut self, hash: &str, work: u64) -> Result<&Header, HeaderErr> {
        if hash.trim().is_empty() {
            return Err(HeaderErr::EmptyHash);
        }
        if work == 0 {
            return Err(HeaderErr::ZeroWork);
        }
        let tip = self.tip();
        let next = Header {
            hash: hash.into(),
            prev: tip.hash.clone(),
            work,
            height: tip.height + 1,
        };
        self.cumulative_work = self
            .cumulative_work
            .checked_add(work)
            .ok_or(HeaderErr::ZeroWork)?;
        self.headers.push(next);
        Ok(self.tip())
    }

    /// Verify a foreign tip would be accepted (higher cumulative work + linked).
    pub fn prefer_candidate(
        &self,
        candidate_prev: &str,
        candidate_work_total: u64,
    ) -> Result<(), HeaderErr> {
        if candidate_prev.trim().is_empty() {
            return Err(HeaderErr::EmptyPrev);
        }
        if candidate_work_total <= self.cumulative_work {
            return Err(HeaderErr::LowerWork {
                have: self.cumulative_work,
                candidate: candidate_work_total,
            });
        }
        Ok(())
    }

    pub fn verify_link(parent: &Header, child: &Header) -> Result<(), HeaderErr> {
        if child.prev != parent.hash {
            return Err(HeaderErr::BrokenLink {
                expected_prev: parent.hash.clone(),
                got: child.prev.clone(),
            });
        }
        if child.height != parent.height + 1 {
            return Err(HeaderErr::DuplicateHeight);
        }
        if child.work == 0 {
            return Err(HeaderErr::ZeroWork);
        }
        Ok(())
    }
}

/// Legacy façade.
pub fn header_ok(prev: &str, expect_prev: &str, work: u64) -> bool {
    !prev.is_empty() && prev == expect_prev && work > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_chain_and_accumulates_work() {
        let mut c = HeaderChain::genesis("g", 10).unwrap();
        c.append("h1", 5).unwrap();
        c.append("h2", 7).unwrap();
        assert_eq!(c.cumulative_work(), 22);
        assert_eq!(c.tip().hash, "h2");
        assert_eq!(c.tip().prev, "h1");
        assert_eq!(c.len(), 3);
    }

    #[test]
    fn rejects_zero_work_and_lower_work_candidate() {
        assert_eq!(HeaderChain::genesis("g", 0).err(), Some(HeaderErr::ZeroWork));
        let mut c = HeaderChain::genesis("g", 10).unwrap();
        c.append("h1", 5).unwrap();
        assert_eq!(c.append("h2", 0).err(), Some(HeaderErr::ZeroWork));
        assert_eq!(
            c.prefer_candidate("h1", 12),
            Err(HeaderErr::LowerWork {
                have: 15,
                candidate: 12
            })
        );
        assert!(c.prefer_candidate("h1", 20).is_ok());
        assert!(header_ok("p", "p", 1));
        assert!(!header_ok("p", "q", 1));
    }

    #[test]
    fn verify_link_detects_break() {
        let p = Header {
            hash: "a".into(),
            prev: String::new(),
            work: 1,
            height: 0,
        };
        let good = Header {
            hash: "b".into(),
            prev: "a".into(),
            work: 2,
            height: 1,
        };
        let bad = Header {
            hash: "c".into(),
            prev: "x".into(),
            work: 2,
            height: 1,
        };
        assert!(HeaderChain::verify_link(&p, &good).is_ok());
        assert!(matches!(
            HeaderChain::verify_link(&p, &bad),
            Err(HeaderErr::BrokenLink { .. })
        ));
    }
}
