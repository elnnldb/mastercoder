//! Lab 09-01 — rid parse
//!
//! **WHY:** Simulcast uses RID (restriction identifier) per layer.
//! **WORKED EXAMPLE:** Parse rid token.
//! **HARD MODE:** Wipe; rebuild until green.
//! DEFENSIVE / INTEROP ONLY — WebRTC sketches; no crypto forge / abuse.


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rid(pub String);

pub fn parse_rid(s: &str) -> Option<Rid> {
    let t = s.trim();
    if t.is_empty() || t.contains(' ') {
        None
    } else {
        Some(Rid(t.into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        assert_eq!(parse_rid("high").unwrap().0, "high");
        assert!(parse_rid("").is_none());
        assert!(parse_rid("a b").is_none());
    }
}

