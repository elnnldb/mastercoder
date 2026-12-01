//! Lab 05-02 — Longest-prefix MSISDN match
//!
//! **WHY:** More specific NDC prefixes must beat country-only routes.
//! **WORKED EXAMPLE:** Choose longest matching prefix.
//! **HARD MODE:** Wipe; rebuild LPM.

use crate::lab_05_01_msisdn_prefix_route::RouteEntry;

pub fn longest_prefix_match<'a>(table: &'a [RouteEntry], msisdn: &str) -> Option<&'a str> {
    table
        .iter()
        .filter(|e| msisdn.starts_with(&e.prefix))
        .max_by_key(|e| e.prefix.len())
        .map(|e| e.smsc_id.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_longer_prefix() {
        let table = vec![
            RouteEntry {
                prefix: "44".into(),
                smsc_id: "uk-default".into(),
            },
            RouteEntry {
                prefix: "4477".into(),
                smsc_id: "uk-mobile".into(),
            },
        ];
        assert_eq!(longest_prefix_match(&table, "447700900123"), Some("uk-mobile"));
        assert_eq!(longest_prefix_match(&table, "441234"), Some("uk-default"));
        assert_eq!(longest_prefix_match(&table, "33"), None);
    }
}
