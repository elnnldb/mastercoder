//! Lab 09-02 — layer select
//!
//! **WHY:** Select simulcast layer by rid preference.
//! **WORKED EXAMPLE:** Pick first available preferred rid.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


use crate::lab_09_01_rid_parse::Rid;

pub fn select_layer(available: &[Rid], preferred: &[&str]) -> Option<Rid> {
    for p in preferred {
        if let Some(r) = available.iter().find(|r| r.0 == *p) {
            return Some(r.clone());
        }
    }
    available.first().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers() {
        let avail = vec![Rid("low".into()), Rid("mid".into()), Rid("high".into())];
        assert_eq!(select_layer(&avail, &["high", "mid"]).unwrap().0, "high");
        assert_eq!(select_layer(&avail, &["ultra"]).unwrap().0, "low");
    }
}

