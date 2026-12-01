//! Lab 08-01 — Add and strip headers
//!
//! **WHY:** Gateways inject correlation ids and strip hop-by-hop / sensitive headers.
//! **WORKED EXAMPLE:** Apply add + strip transforms.
//! **HARD MODE:** Wipe; rebuild header mutators.

use std::collections::BTreeMap;

pub type Headers = BTreeMap<String, String>;

pub fn add_header(h: &mut Headers, name: &str, value: &str) {
    h.insert(name.to_ascii_lowercase(), value.to_string());
}

pub fn strip_headers(h: &mut Headers, names: &[&str]) {
    for n in names {
        h.remove(&n.to_ascii_lowercase());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_strip() {
        let mut h = Headers::new();
        add_header(&mut h, "X-Request-Id", "abc");
        add_header(&mut h, "Authorization", "secret");
        strip_headers(&mut h, &["authorization"]);
        assert_eq!(h.get("x-request-id").unwrap(), "abc");
        assert!(!h.contains_key("authorization"));
    }
}
