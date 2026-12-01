//! Lab 01-01 — JSON-RPC request validation
//!
//! **WHY:** Malformed envelopes must not reach handlers.
//! **HARD MODE:** Wipe; rebuild `validate_request`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    pub id: Option<String>,
}

pub fn validate_request(r: &JsonRpcRequest) -> Result<(), &'static str> {
    if r.jsonrpc != "2.0" {
        return Err("bad-version");
    }
    if r.method.is_empty() || r.method.starts_with("rpc.") {
        return Err("bad-method");
    }
    Ok(())
}

pub fn is_notification(r: &JsonRpcRequest) -> bool {
    r.id.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok_req() -> JsonRpcRequest {
        JsonRpcRequest {
            jsonrpc: "2.0".into(),
            method: "sum".into(),
            id: Some("1".into()),
        }
    }

    #[test]
    fn accepts_valid() {
        assert!(validate_request(&ok_req()).is_ok());
        assert!(!is_notification(&ok_req()));
    }

    #[test]
    fn rejects_bad_version_and_reserved() {
        let mut r = ok_req();
        r.jsonrpc = "1.0".into();
        assert_eq!(validate_request(&r), Err("bad-version"));
        r.jsonrpc = "2.0".into();
        r.method = "rpc.discover".into();
        assert_eq!(validate_request(&r), Err("bad-method"));
    }

    #[test]
    fn notification_has_no_id() {
        let mut r = ok_req();
        r.id = None;
        assert!(is_notification(&r));
    }
}
