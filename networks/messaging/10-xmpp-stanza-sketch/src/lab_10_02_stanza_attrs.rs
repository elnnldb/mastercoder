//! Lab 10-02 — XMPP stanza attrs
//!
//! **WHY:** Stanzas carry to/from/type/id addressing attributes.
//! **WORKED EXAMPLE:** Parse attr map + validate iq type.
//! **HARD MODE:** Wipe; rebuild.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StanzaAttrs {
    pub to: Option<String>,
    pub from: Option<String>,
    pub stanza_type: Option<String>,
    pub id: Option<String>,
}

pub fn attrs_from_map(m: &HashMap<&str, &str>) -> StanzaAttrs {
    StanzaAttrs {
        to: m.get("to").map(|s| (*s).to_string()),
        from: m.get("from").map(|s| (*s).to_string()),
        stanza_type: m.get("type").map(|s| (*s).to_string()),
        id: m.get("id").map(|s| (*s).to_string()),
    }
}

pub fn iq_type_ok(t: &str) -> bool {
    matches!(t, "get" | "set" | "result" | "error")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_attrs() {
        let mut m = HashMap::new();
        m.insert("to", "a@x");
        m.insert("from", "b@y");
        m.insert("type", "get");
        m.insert("id", "1");
        let a = attrs_from_map(&m);
        assert_eq!(a.to.as_deref(), Some("a@x"));
        assert_eq!(a.from.as_deref(), Some("b@y"));
        assert!(iq_type_ok(a.stanza_type.as_deref().unwrap()));
        assert!(!iq_type_ok("chat"));
    }
}
