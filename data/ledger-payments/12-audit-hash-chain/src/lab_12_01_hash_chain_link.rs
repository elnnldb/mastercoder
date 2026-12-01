//! Lab 12-01 — audit hash chain link (toy hash)
//!
//! **WHY:** Append-only audit logs detect tampering by chaining
//! `hash(prev || entry)`. A break means rewrite or truncation.
//! **WORKED EXAMPLE:** genesis → link("pay:1") → link("pay:2"); digest stable.
//! **HARD MODE:** Wipe; rebuild `AuditChain::append`.
//! TOY HASH (FNV-1a style) — NOT cryptographic. NO PAN in payloads.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainErr {
    EmptyEntry,
    EmptyPrev,
}

/// TOY non-cryptographic 64-bit FNV-1a over UTF-8 bytes.
pub fn toy_fnv1a(data: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

pub fn link_digest(prev: &str, entry: &str) -> Result<String, ChainErr> {
    if prev.is_empty() {
        return Err(ChainErr::EmptyPrev);
    }
    if entry.trim().is_empty() {
        return Err(ChainErr::EmptyEntry);
    }
    Ok(toy_fnv1a(&format!("{prev}||{entry}")))
}

/// Legacy façade — string concat only (superseded by digest helpers).
pub fn link(prev: &str, payload: &str) -> String {
    format!("{prev}|{payload}")
}

#[derive(Debug, Clone)]
pub struct AuditChain {
    tip: String,
    len: usize,
}

impl AuditChain {
    pub fn genesis(seed: &str) -> Result<Self, ChainErr> {
        if seed.trim().is_empty() {
            return Err(ChainErr::EmptyEntry);
        }
        Ok(Self {
            tip: toy_fnv1a(seed),
            len: 1,
        })
    }

    pub fn tip(&self) -> &str {
        &self.tip
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn append(&mut self, entry: &str) -> Result<&str, ChainErr> {
        let next = link_digest(&self.tip, entry)?;
        self.tip = next;
        self.len += 1;
        Ok(&self.tip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_digests() {
        let a = link_digest("prev", "entry-1").unwrap();
        let b = link_digest("prev", "entry-1").unwrap();
        assert_eq!(a, b);
        assert_ne!(link_digest("prev", "entry-2").unwrap(), a);
        assert_eq!(link("a", "b"), "a|b");
    }

    #[test]
    fn chain_grows() {
        let mut c = AuditChain::genesis("genesis").unwrap();
        let t0 = c.tip().to_string();
        c.append("pay:1").unwrap();
        assert_ne!(c.tip(), t0);
        assert_eq!(c.len(), 2);
        c.append("pay:2").unwrap();
        assert_eq!(c.len(), 3);
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(AuditChain::genesis("  ").err(), Some(ChainErr::EmptyEntry));
        assert_eq!(link_digest("", "x"), Err(ChainErr::EmptyPrev));
        assert_eq!(link_digest("p", ""), Err(ChainErr::EmptyEntry));
        let mut c = AuditChain::genesis("g").unwrap();
        assert_eq!(c.append("").err(), Some(ChainErr::EmptyEntry));
    }
}
