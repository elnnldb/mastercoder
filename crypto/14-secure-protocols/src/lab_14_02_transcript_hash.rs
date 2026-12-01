//! Lab 14-02 — transcript hash binding
//!
//! **WHY:** Bind signatures/MACs to the full conversation so messages cannot be
//! spliced across sessions.
//!
//! **WORKED EXAMPLE:** finalize transcript into a binding tag.
//!
//! **HARD MODE:** blank and rebuild in 48h.

use ring::digest::{Context, SHA256};
use ring::hmac;

pub fn transcript_hash(messages: &[&[u8]]) -> Vec<u8> {
    let mut ctx = Context::new(&SHA256);
    for m in messages {
        let len = (m.len() as u32).to_be_bytes();
        ctx.update(&len);
        ctx.update(m);
    }
    ctx.finish().as_ref().to_vec()
}

pub fn bind_mac(key: &[u8], messages: &[&[u8]]) -> Vec<u8> {
    let mac_key = hmac::Key::new(hmac::HMAC_SHA256, key);
    hmac::sign(&mac_key, &transcript_hash(messages))
        .as_ref()
        .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binding_changes_with_transcript() {
        let t1 = bind_mac(b"k", &[b"a", b"b"]);
        let t2 = bind_mac(b"k", &[b"a", b"c"]);
        assert_ne!(t1, t2);
        assert_eq!(transcript_hash(&[b"x"]).len(), 32);
    }
}
