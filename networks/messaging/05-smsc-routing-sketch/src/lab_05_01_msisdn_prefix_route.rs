//! Lab 05-01 — MSISDN prefix → SMSC route
//!
//! **WHY:** SMSCs route by destination number prefix (CC/NDC sketches).
//! **WORKED EXAMPLE:** Exact prefix table lookup.
//! **HARD MODE:** Wipe; rebuild table.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteEntry {
    pub prefix: String,
    pub smsc_id: String,
}

pub fn lookup_exact<'a>(table: &'a [RouteEntry], msisdn: &str) -> Option<&'a str> {
    table
        .iter()
        .find(|e| msisdn.starts_with(&e.prefix))
        .map(|e| e.smsc_id.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_matching_prefix() {
        let table = vec![
            RouteEntry {
                prefix: "1".into(),
                smsc_id: "us-smsc".into(),
            },
            RouteEntry {
                prefix: "44".into(),
                smsc_id: "uk-smsc".into(),
            },
        ];
        assert_eq!(lookup_exact(&table, "447700900123"), Some("uk-smsc"));
        assert_eq!(lookup_exact(&table, "15551212"), Some("us-smsc"));
        assert_eq!(lookup_exact(&table, "999"), None);
    }
}
