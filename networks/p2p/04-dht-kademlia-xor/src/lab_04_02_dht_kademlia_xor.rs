//! Lab 04-02 — K-bucket insert sketch
//!
//! **WHY:** Buckets cap contacts per distance range.
//! **WORKED EXAMPLE:** Multi-case fail-closed gates.
//! **HARD MODE:** Wipe; rebuild from tests only.
//! Host façade — defensive only; no live network/browser automation.


#[derive(Debug, Clone)]
pub struct KBucket {
    pub cap: usize,
    pub nodes: Vec<String>,
}

impl KBucket {
    pub fn new(cap: usize) -> Self {
        Self { cap, nodes: Vec::new() }
    }

    pub fn insert(&mut self, id: String) -> Result<(), &'static str> {
        if id.is_empty() {
            return Err("empty-id");
        }
        if self.nodes.iter().any(|n| n == &id) {
            return Ok(());
        }
        if self.nodes.len() >= self.cap {
            return Err("bucket-full");
        }
        self.nodes.push(id);
        Ok(())
    }
}


/// Operator hint for fail-closed error codes (façade only).
pub fn hint_for(code: &str) -> &'static str {
    match code {
        "empty" | "zero-cap" | "too-many" | "too-long" | "short" | "truncated" => "check-input-bounds",
        "flood" | "stale" | "banned" | "sybil" | "low-diversity" => "deny-peer",
        "oversize" | "bucket-full" | "full" | "at-cap" => "enforce-cap",
        _ => "unknown-fail-closed",
    }
}

pub fn deny_unknown_hint(code: &str) -> bool {
    hint_for(code) == "unknown-fail-closed"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_until_full() {
        let mut b = KBucket::new(2);
        assert!(b.insert("a".into()).is_ok());
        assert!(b.insert("b".into()).is_ok());
        assert_eq!(b.insert("c".into()), Err("bucket-full"));
    }

    #[test]
    fn dedup_ok() {
        let mut b = KBucket::new(2);
        assert!(b.insert("a".into()).is_ok());
        assert!(b.insert("a".into()).is_ok());
        assert_eq!(b.nodes.len(), 1);
    }

    #[test]
    fn empty_reject() {
        let mut b = KBucket::new(2);
        assert_eq!(b.insert(String::new()), Err("empty-id"));
    }
    #[test]
    fn operator_hints() {
        assert_eq!(hint_for("empty"), "check-input-bounds");
        assert_eq!(hint_for("flood"), "deny-peer");
        assert!(deny_unknown_hint("not-a-real-code"));
    }

}
