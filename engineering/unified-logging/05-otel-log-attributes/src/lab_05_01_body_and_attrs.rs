//! Lab 05-01 — Body and attributes
//!
//! **WHY:** Body is the message; attributes are structured context.
//! **WORKED EXAMPLE:** Build OtelLog with body + map.
//! **HARD MODE:** Wipe; rebuild OtelLog helpers.
//! **FIDELITY:** OTel Logs model sketch — not SDK wire format.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtelLog {
    pub body: String,
    pub attributes: Vec<(String, String)>,
    pub dropped_attributes_count: u32,
}

pub fn make_log(body: &str, attrs: &[(&str, &str)]) -> OtelLog {
    OtelLog {
        body: body.to_string(),
        attributes: attrs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect(),
        dropped_attributes_count: 0,
    }
}

pub fn attr_get<'a>(log: &'a OtelLog, key: &str) -> Option<&'a str> {
    log.attributes
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_body_and_attrs() {
        let log = make_log("started", &[("svc", "api"), ("env", "dev")]);
        assert_eq!(log.body, "started");
        assert_eq!(attr_get(&log, "svc"), Some("api"));
        assert_eq!(log.dropped_attributes_count, 0);
    }
}
