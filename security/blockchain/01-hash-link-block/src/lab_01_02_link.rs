//! Lab 01-02 — hash-link verify + break detection
//!
//! **WHY:** Each header's `prev` must equal the prior block's digest. A single
//! mismatched link partitions the chain; detectors report the first break index.
//! **WORKED EXAMPLE:** [H0, H1.prev=hash(H0)] → Ok; H1.prev=`dead` → BreakAt(1).

use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkErr {
    EmptyChain,
    BreakAt {
        index: usize,
        expected_prev: String,
        got_prev: String,
    },
    HashMismatch {
        index: usize,
        computed: String,
        claimed: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedHeader {
    pub prev: String,
    pub merkle: String,
    pub nonce: u64,
    /// Claimed block hash (digest of this header).
    pub hash: String,
}

fn fnv1a64(data: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in data {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub fn compute_hash(prev: &str, merkle: &str, nonce: u64) -> String {
    let mut buf = Vec::new();
    buf.extend_from_slice(prev.as_bytes());
    buf.push(b'|');
    buf.extend_from_slice(merkle.as_bytes());
    buf.push(b'|');
    buf.extend_from_slice(&nonce.to_le_bytes());
    format!("{:016x}", fnv1a64(&buf))
}

pub fn make_header(prev: &str, merkle: &str, nonce: u64) -> LinkedHeader {
    let hash = compute_hash(prev, merkle, nonce);
    LinkedHeader {
        prev: prev.to_string(),
        merkle: merkle.to_string(),
        nonce,
        hash,
    }
}

/// Verify consecutive link integrity and claimed digests.
pub fn verify_chain(headers: &[LinkedHeader]) -> Result<(), LinkErr> {
    if headers.is_empty() {
        return Err(LinkErr::EmptyChain);
    }
    for (i, h) in headers.iter().enumerate() {
        let computed = compute_hash(&h.prev, &h.merkle, h.nonce);
        if computed != h.hash {
            return Err(LinkErr::HashMismatch {
                index: i,
                computed,
                claimed: h.hash.clone(),
            });
        }
        if i > 0 {
            let expected = &headers[i - 1].hash;
            if &h.prev != expected {
                return Err(LinkErr::BreakAt {
                    index: i,
                    expected_prev: expected.clone(),
                    got_prev: h.prev.clone(),
                });
            }
        }
    }
    Ok(())
}

pub fn linked(prev_hash: &str, header_prev: &str) -> Result<(), LinkErr> {
    if prev_hash == header_prev {
        Ok(())
    } else {
        Err(LinkErr::BreakAt {
            index: 1,
            expected_prev: prev_hash.to_string(),
            got_prev: header_prev.to_string(),
        })
    }
}

pub fn describe_break(err: &LinkErr) -> String {
    match err {
        LinkErr::EmptyChain => "empty chain".into(),
        LinkErr::BreakAt {
            index,
            expected_prev,
            got_prev,
        } => {
            let mut s = String::new();
            let _ = write!(
                s,
                "break at {index}: expected prev={expected_prev} got={got_prev}"
            );
            s
        }
        LinkErr::HashMismatch {
            index,
            computed,
            claimed,
        } => format!("hash mismatch at {index}: computed={computed} claimed={claimed}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_two_block_link() {
        let g = make_header("0", "mg", 0);
        let b1 = make_header(&g.hash, "m1", 1);
        verify_chain(&[g.clone(), b1.clone()]).unwrap();
        linked(&g.hash, &b1.prev).unwrap();
    }

    #[test]
    fn detects_break_and_hash_tamper() {
        let g = make_header("0", "mg", 0);
        let mut bad = make_header(&g.hash, "m1", 1);
        bad.prev = "deadbeef".into();
        // Recompute claimed digest so the failure is the prev-link, not hash self-check.
        bad.hash = compute_hash(&bad.prev, &bad.merkle, bad.nonce);
        let err = verify_chain(&[g.clone(), bad]).unwrap_err();
        assert!(matches!(err, LinkErr::BreakAt { index: 1, .. }));
        assert!(describe_break(&err).contains("break at 1"));

        let mut tampered = make_header(&g.hash, "m1", 1);
        tampered.hash = "0000000000000000".into();
        assert!(matches!(
            verify_chain(&[g, tampered]),
            Err(LinkErr::HashMismatch { index: 1, .. })
        ));
        assert_eq!(verify_chain(&[]), Err(LinkErr::EmptyChain));
        assert!(linked("a", "b").is_err());
    }
}
