//! Lab 07-01 — DoH response content-type gate (RFC 8484)
//!
//! **WHY:** JSON DNS responses must use `application/dns-json` not opaque HTML.
//! **HARD MODE:** Wipe; rebuild `admit_doh_content_type`.

pub const DOH_JSON: &str = "application/dns-json";
pub const DOH_MSG: &str = "application/dns-message";

pub fn admit_doh_content_type(ct: &str) -> Result<&'static str, &'static str> {
    let ct = ct.split(';').next().unwrap_or(ct).trim();
    match ct {
        DOH_JSON => Ok(DOH_JSON),
        DOH_MSG => Ok(DOH_MSG),
        _ => Err("deny-content-type"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ok() {
        assert_eq!(
            admit_doh_content_type("application/dns-json; charset=utf-8"),
            Ok(DOH_JSON)
        );
    }

    #[test]
    fn html_denied() {
        assert_eq!(admit_doh_content_type("text/html"), Err("deny-content-type"));
    }
}
