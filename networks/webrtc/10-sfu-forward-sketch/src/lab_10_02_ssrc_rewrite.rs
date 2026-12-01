//! Lab 10-02 — ssrc rewrite
//!
//! **WHY:** SFUs often rewrite SSRC on the egress path (mental model).
//! **WORKED EXAMPLE:** Map ingress SSRC → egress SSRC.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use std::collections::HashMap;

pub fn rewrite_ssrc(map: &HashMap<u32, u32>, ingress: u32) -> Option<u32> {
    map.get(&ingress).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps() {
        let mut m = HashMap::new();
        m.insert(111, 999);
        assert_eq!(rewrite_ssrc(&m, 111), Some(999));
        assert_eq!(rewrite_ssrc(&m, 1), None);
    }
}

