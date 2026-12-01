//! Refuse AEAD nonce reuse; persist seen nonces for tests.

use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct NoncePolicy {
    pub seen: HashSet<Vec<u8>>,
    pub max: usize,
}

impl NoncePolicy {
    pub fn new(max: usize) -> Result<Self, &'static str> {
        if max == 0 { return Err("zero-max"); }
        Ok(Self { seen: HashSet::new(), max })
    }

    pub fn check_and_record(&mut self, nonce: &[u8]) -> Result<(), &'static str> {
        if nonce.is_empty() { return Err("empty-nonce"); }
        if nonce.len() < 8 { return Err("short-nonce"); }
        if self.seen.contains(nonce) { return Err("reuse"); }
        if self.seen.len() >= self.max { return Err("capacity"); }
        self.seen.insert(nonce.to_vec());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_once() {
        let mut p = NoncePolicy::new(4).unwrap();
        assert!(p.check_and_record(&[1u8; 12]).is_ok());
        assert_eq!(p.check_and_record(&[1u8; 12]), Err("reuse"));
    }
    #[test]
    fn rejects_short() {
        let mut p = NoncePolicy::new(2).unwrap();
        assert_eq!(p.check_and_record(&[1,2,3]), Err("short-nonce"));
    }
}
