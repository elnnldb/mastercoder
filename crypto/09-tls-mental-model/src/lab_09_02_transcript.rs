//! Lab 09-02 — transcript accumulate
//!
//! **WHY:** Handshake integrity binds to the transcript hash of messages exchanged.
//! Sketch: append messages; digest; domain-separate labels.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::digest::{Context, Digest, SHA256};

pub struct Transcript {
    parts: Vec<Vec<u8>>,
}

impl Transcript {
    pub fn new() -> Self {
        Self { parts: Vec::new() }
    }

    pub fn add(&mut self, label: &str, msg: &[u8]) {
        let mut part = label.as_bytes().to_vec();
        part.push(b':');
        part.extend_from_slice(msg);
        self.parts.push(part);
    }

    pub fn digest(&self) -> Digest {
        let mut ctx = Context::new(&SHA256);
        for p in &self.parts {
            ctx.update(p);
        }
        ctx.finish()
    }
}

impl Default for Transcript {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_matters() {
        let mut a = Transcript::new();
        a.add("CH", b"1");
        a.add("SH", b"2");
        let mut b = Transcript::new();
        b.add("SH", b"2");
        b.add("CH", b"1");
        assert_ne!(a.digest().as_ref(), b.digest().as_ref());
    }

    #[test]
    fn stable_for_same_messages() {
        let mut t1 = Transcript::new();
        t1.add("CH", b"abc");
        let mut t2 = Transcript::new();
        t2.add("CH", b"abc");
        assert_eq!(t1.digest().as_ref(), t2.digest().as_ref());
    }
}
