//! Lab 08-02 — Rename request headers
//!
//! **WHY:** Upstream contracts may expect different header names than clients send.
//! **WORKED EXAMPLE:** Rename map preserving value.
//! **HARD MODE:** Wipe; rebuild rename.

use std::collections::BTreeMap;

pub type Headers = BTreeMap<String, String>;

pub fn rename_header(h: &mut Headers, from: &str, to: &str) -> bool {
    let key = from.to_ascii_lowercase();
    if let Some(v) = h.remove(&key) {
        h.insert(to.to_ascii_lowercase(), v);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renames_when_present() {
        let mut h = Headers::new();
        h.insert("x-api-key".into(), "k".into());
        assert!(rename_header(&mut h, "X-Api-Key", "X-Upstream-Key"));
        assert_eq!(h.get("x-upstream-key").unwrap(), "k");
        assert!(!h.contains_key("x-api-key"));
    }

    #[test]
    fn missing_is_false() {
        let mut h = Headers::new();
        assert!(!rename_header(&mut h, "X-Missing", "Y"));
    }
}
