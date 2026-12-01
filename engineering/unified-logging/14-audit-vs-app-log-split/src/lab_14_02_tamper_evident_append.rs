//! Lab 14-02 — Tamper-evident append
//!
//! **WHY:** Detect gap/tamper via hash chain sketch.
//! **WORKED EXAMPLE:** append links prev_hash; verify detects break.
//! **HARD MODE:** Wipe; rebuild AuditChain.
//! **FIDELITY:** Toy hash-chain sketch — not a WORM appliance or HSM.

fn toy_hash(prev: u64, payload: &str) -> u64 {
    let mut h = prev ^ 0x9e3779b97f4a7c15;
    for b in payload.as_bytes() {
        h = h.wrapping_mul(31).wrapping_add(*b as u64);
    }
    h
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEntry {
    pub payload: String,
    pub prev_hash: u64,
    pub hash: u64,
}

#[derive(Debug, Default)]
pub struct AuditChain {
    pub entries: Vec<AuditEntry>,
}

impl AuditChain {
    pub fn append(&mut self, payload: &str) {
        let prev = self.entries.last().map(|e| e.hash).unwrap_or(0);
        let hash = toy_hash(prev, payload);
        self.entries.push(AuditEntry {
            payload: payload.to_string(),
            prev_hash: prev,
            hash,
        });
    }

    pub fn verify(&self) -> bool {
        let mut prev = 0u64;
        for e in &self.entries {
            if e.prev_hash != prev {
                return false;
            }
            if toy_hash(prev, &e.payload) != e.hash {
                return false;
            }
            prev = e.hash;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_verifies() {
        let mut c = AuditChain::default();
        c.append("login ada");
        c.append("deny root");
        assert!(c.verify());
    }

    #[test]
    fn detects_tamper() {
        let mut c = AuditChain::default();
        c.append("login ada");
        c.append("deny root");
        c.entries[1].payload = "deny nobody".into();
        assert!(!c.verify());
    }
}
